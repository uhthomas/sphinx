const getChallengeToken = () => {
  for (const cookie of document.cookie.split(";")) {
    const [name, value] = cookie.trim().split("=");
    if (name === "sphinx_challenge_token") {
      return value;
    }
  }
  return null;
}

const challengeToken = getChallengeToken();

console.log(challengeToken);

const challengeTokenData = JSON.parse(atob(challengeToken.split(".")[1]));

console.log(challengeTokenData);

// https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Math/clz32#implementing_count_leading_ones_and_beyond
const ctz = (x) => {
  x >>>= 0; // coerce to Uint32
  if (x === 0) {
    // skipping this step would make it return -1
    return 32;
  }
  x &= -x; // equivalent to `int = int & (~int + 1)`
  return 31 - Math.clz32(x);
}


const findNonce = async () => {
  for (let nonce = 0; ; nonce++) {
    const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(challengeToken + nonce));

    let trailingZeroes = 0
    for (let i = digest.byteLength - 4; i >= 0; i -= 4) {
      const z = ctz(new DataView(digest, i).getUint32())
      trailingZeroes += z;
      if (trailingZeroes >= challengeTokenData.difficulty) {
        console.log(`Found nonce: ${nonce}`);
        console.log(`digest: ${digest}`);
        const hex = Array.from(new Uint8Array(digest)).map(b => b.toString(16).padStart(2, '0')).join('');
        console.log(`hex: ${hex}`);
        return nonce;
      }
      if (z < 32) {
        break;
      }
    }

    // const x = new DataView(digest, digest.byteLength - 4).getUint32();

    // if (ctz(x) >= challengeTokenData.difficulty) {
    //   console.log(`Found nonce: ${nonce}`);
    // console.log(`digest: ${digest}`);
    // const hex = Array.from(new Uint8Array(digest)).map(b => b.toString(16).padStart(2, '0')).join('');
    // console.log(`hex: ${hex}`);
    //   return nonce;
    // }


    // const hex = Array.from(new Uint8Array(digest)).map(b => b.toString(16).padStart(2, '0')).join('');
    // if (hex.startsWith("0000")) {
    //   console.log(`Found nonce: ${nonce}, hash: ${hex}`);
    //   return nonce;
    // }
  }
};



const nonce = await findNonce();

console.log(nonce);

setTimeout(() => {
  const form = document.createElement("form");
  form.method = "POST";
  form.action = "/";

  const nonceInput = document.createElement("input");
  nonceInput.type = "hidden";
  nonceInput.name = "nonce";
  nonceInput.value = nonce;

  form.appendChild(nonceInput);

  document.body.appendChild(form);

  form.submit();

}, 2000);
