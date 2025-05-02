use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue};
use axum::response::IntoResponse;
// use axum::http::{header, HeaderValue};
use axum::Form;
use axum::{
    response::{Html, Redirect},
    routing::{get, post},
    Router,
};
use axum_extra::extract::cookie::{self, Cookie};
use axum_extra::extract::CookieJar;
use base64::engine::general_purpose::URL_SAFE;
use base64::Engine as _;
use clap::Parser;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Validation};
use ring::digest::{self, SHA256};
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde::{Deserialize, Serialize};
use serde_json::json;
use time::{self, Duration};

#[derive(Parser, Debug)]
#[command(name = "sphinx")]
#[command(version, about, long_about = None)]
struct Args {
    /// Address to bind to.
    #[arg(short, long, env = "SPHINX_ADDR", default_value = "0.0.0.0:3000")]
    addr: String,

    /// Path to the ed25519 private key in PEM format, keys will be generated
    /// if not provided.
    #[arg(short, long, env = "SPHINX_PRIVATE_KEY_FILE")]
    private_key_file: Option<String>,

    /// Proof of work difficulty in bits.
    #[arg(short, long, env = "SPHINX_DIFFICULTY", default_value_t = 4)]
    difficulty: u8,
    // challlenge_duration: time::Duration,

    // duration: time::Duration,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChallengeClaims {
    aud: String, // Optional. Audience
    exp: u64, // Required (validate_exp defaults to true in validation). Expiration time (as UTC timestamp)
    iat: u64, // Optional. Issued at (as UTC timestamp)
    iss: String, // Optional. Issuer
    nbf: u64, // Optional. Not Before (as UTC timestamp)
    sub: String, // Optional. Subject (whom token refers to)

    difficulty: u8,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    aud: String, // Optional. Audience
    exp: u64, // Required (validate_exp defaults to true in validation). Expiration time (as UTC timestamp)
    iat: u64, // Optional. Issued at (as UTC timestamp)
    iss: String, // Optional. Issuer
    nbf: u64, // Optional. Not Before (as UTC timestamp)
    sub: String, // Optional. Subject (whom token refers to)

              // challenge: String,
              // nonce: u64,
}

#[derive(Clone)]
struct AppState {
    public_key: Vec<u8>,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    difficulty: u8,
}

fn keypair(private_key_file: Option<String>) -> (Vec<u8>, EncodingKey, DecodingKey) {
    let doc = match private_key_file {
        Some(path) => std::fs::read(path).unwrap(),
        None => {
            let doc = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
            doc.as_ref().to_vec()
        }
    };

    let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(doc.as_ref()).unwrap();
    let public_key = pair.public_key();

    (
        public_key.as_ref().to_vec(),
        EncodingKey::from_ed_der(doc.as_ref()),
        DecodingKey::from_ed_der(public_key.as_ref()),
    )
}

#[tokio::main]
async fn main() {
    // tracing_subscriber::fmt::init();

    let args = Args::parse();

    let (public_key, encoding_key, decoding_key) = keypair(args.private_key_file);

    let app_state = AppState {
        public_key,
        encoding_key,
        decoding_key,
        difficulty: 20,
    };

    // we should also have a route for jwks, so that envoy can read it, instead
    // of having to pass the secret to envoy too (easier setup).
    let app = Router::new()
        .route("/", get(challenge))
        .route("/", post(verify))
        .route("/main.css", get(serve_css))
        .route("/main.mjs", get(serve_js))
        .route("/.well-known/jwks.json", get(jwks))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn challenge(
    State(state): State<AppState>,
    jar: CookieJar,
) -> (CookieJar, Html<&'static [u8]>) {
    let now = time::UtcDateTime::now();

    let claims = ChallengeClaims {
        aud: "https://sphinx.6f.io/challenge".to_string(),
        iat: now.unix_timestamp() as u64,
        nbf: now.unix_timestamp() as u64,
        iss: "https://sphinx.6f.io".to_string(),
        // todo do we need sub?
        sub: "challenge".to_string(),
        exp: now
            .checked_add(Duration::minutes(5))
            .unwrap()
            .unix_timestamp() as u64,
        difficulty: state.difficulty,
    };

    let token = encode(
        &jsonwebtoken::Header::new(Algorithm::EdDSA),
        &claims,
        &state.encoding_key,
    )
    .unwrap();

    (
        jar.add(
            Cookie::build(("sphinx_challenge_token", token))
                .max_age(time::Duration::minutes(5))
                // .domain("example.com")
                .http_only(false)
                // .secure(true)
                .same_site(cookie::SameSite::Strict)
                .path("/"),
        ),
        Html(include_bytes!("../assets/index.html")),
    )
}

#[derive(Deserialize)]
struct VerifyRequest {
    nonce: u64,
}

async fn verify(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(data): Form<VerifyRequest>,
) -> impl IntoResponse {
    let challenge_token = jar
        .get("sphinx_challenge_token")
        .unwrap()
        .value()
        .to_string();

    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.set_audience(&["https://sphinx.6f.io/challenge"]);
    validation.set_issuer(&["https://sphinx.6f.io"]);
    validation.validate_nbf = true;

    let _token_data =
        decode::<ChallengeClaims>(&challenge_token, &state.decoding_key, &validation).unwrap();

    println!(
        "{:?}",
        digest::digest(
            &SHA256,
            &[
                challenge_token.as_bytes(),
                data.nonce.to_string().as_bytes(),
            ]
            .concat(),
        )
    );

    let now = time::UtcDateTime::now();

    let claims = Claims {
        aud: "https://sphinx.6f.io".to_string(),
        iat: now.unix_timestamp() as u64,
        nbf: now.unix_timestamp() as u64,
        iss: "https://sphinx.6f.io".to_string(),
        // todo do we need sub?
        sub: "token".to_string(),
        exp: now
            .checked_add(time::Duration::days(1))
            .unwrap()
            .unix_timestamp() as u64,
    };

    let token = encode(
        &jsonwebtoken::Header::new(Algorithm::EdDSA),
        &claims,
        &state.encoding_key,
    )
    .unwrap();

    (
        jar.remove("sphinx_challenge_token").add(
            Cookie::build(("sphinx_token", token))
                .max_age(time::Duration::minutes(5))
                // .domain("example.com")
                .http_only(false)
                // .secure(true)
                .same_site(cookie::SameSite::Strict)
                .path("/"),
        ),
        Redirect::to("/"),
    )
}

async fn serve_css() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(mime::TEXT_CSS_UTF_8.as_ref()),
    );
    (headers, include_bytes!("../assets/main.css"))
}

async fn serve_js() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(mime::APPLICATION_JAVASCRIPT_UTF_8.as_ref()),
    );
    (headers, include_bytes!("../assets/main.mjs"))
}

async fn jwks(State(state): State<AppState>) -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(mime::APPLICATION_JSON.as_ref()),
    );

    (
        headers,
        json!({
            "keys": [
                {
                    "alg" : "EdDSA",
                    "use" : "sig",
                    "crv": "Ed25519",
                    "x" : URL_SAFE.encode(state.public_key),
                    "kty": "OKP",
                }
            ]
        })
        .to_string(),
    )
}
