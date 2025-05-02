# Sphinx

Sphinx is inspired by [Anubis], but with a different architecture. I thought it
might be more efficient to offload proxying to actual reverse proxies like
Envoy, NGINX or HAProxy and then defer proof of work / JWT generation to Sphinx.
This idea means that it should be faster, scale better, and be more flexible
overall, but unfortunately doesn't really seem to work in practise. The reverse
proxies support JWT verification, and Envoy even supports loading remote JWKS,
but support isn't great and there's little consistency across reverse proxies.
It would probably be possible to write some lua for them, but this makes the
configuration a bit more complex and fragile. One of the goals was to make
things simpler rather than harder.

[Anubis]: https://github.com/TecharoHQ/anubis

In addition, there are some changes to how the service works. Sphinx has a very
small footprint and basic API. A request to / will generate a JWT challenge
cookie and serve some HTML for the client to do proof of work. Then, a POST to /
with the nonce will generate a JWT to then be validated by reverse proxies. The
nice thing is that the challenge is also a JWT and a cookie and so there is very
little complexity or moving parts otherwise. Essentially everything would be
offloaded to the reverse proxy including JWT verification.

It's not really in a usable state, a lot of the configuration isn't there and
the envoy config doesn't even work properly. I'm uploaded it as is for
prosperity and in case this idea ever warrants further development.

See [https://github.com/envoyproxy/envoy/issues/39092](https://github.com/envoyproxy/envoy/issues/39092).
