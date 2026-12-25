# API security

BloodyBGP has an HTTP API and a gRPC API. A person who can use an API can change all routes. Thus, protect the two APIs.

## Default protection

- The two APIs listen only on the local computer.
- If you set a different address, you must also set a token. If there is no token, the daemon does not start.

> **Caution:** The HTTP API uses the listen address of BGP if you do not set `http_listen_addr`. To accept BGP from other computers and keep the HTTP API local, set `http_listen_addr` to `127.0.0.1`.

## Set a token

One token protects the two APIs. A token has 16 to 4096 visible ASCII characters.

1. Make a file with a random token:

   ```sh
   (umask 077; openssl rand -hex 32 > /etc/bloodybgp.token)
   ```

2. Start the daemon with the token file:

   ```sh
   sudo BLOODYBGP_API_TOKEN_FILE=/etc/bloodybgp.token ./bloodybgp
   ```

The configuration file can contain `api_token_file` or `api_token`. Do not use the two fields together.

If the daemon cannot read the token, or if the token is not correct, the daemon does not start.

## Use the token

With `bldctl`:

```sh
export BLDCTL_TOKEN_FILE=/etc/bloodybgp.token
bldctl neighbor
```

With `curl`:

```sh
curl -H "Authorization: Bearer $(cat /etc/bloodybgp.token)" http://127.0.0.1:8080/peers
```

With `grpcurl`:

```sh
grpcurl -plaintext -H "authorization: Bearer $(cat /etc/bloodybgp.token)" \
  -import-path src/grpc/proto -proto gobgp.proto 127.0.0.1:50051 api.GoBgpService/GetBgp
```

The `gobgp` command cannot send a token. Use it only on the local computer with a daemon that has no token.

## What occurs without a correct token

| API | Result |
|---|---|
| HTTP | Status `401` with the code `unauthenticated` |
| gRPC | Status `UNAUTHENTICATED` |
| `GET /health` | The answer contains only the status |

BloodyBGP closes a gRPC connection that does not send a correct token in 10 seconds or in 8 requests.

BloodyBGP does not show the token in logs, errors, metrics, or the exported configuration.

## Use TLS for the gRPC API

1. Get a server certificate and its private key as PEM files. A CA certificate does not operate.
2. Start the daemon with the two files:

   ```sh
   sudo BLOODYBGP_GRPC_TLS_CERT=server.pem BLOODYBGP_GRPC_TLS_KEY=server.key ./bloodybgp
   ```

3. Connect with TLS:

   ```sh
   gobgp --tls --tls-ca-file ca.pem -u localhost global
   ```

BloodyBGP uses only TLS 1.3. It does not support client certificates.

> **Caution:** The TLS package of Blood is a pre-alpha version without a security audit. Do not use it as the only protection on a network that is not safe.

## Protect the HTTP API

The HTTP API does not have TLS. On a network, other persons can read the token. Use one of these methods:

- Keep the HTTP API on `127.0.0.1` and connect through SSH.
- Put a proxy with TLS before the HTTP API.
- Use a VPN.

## Change the token

1. Write the new token to the file.
2. Start the daemon again. A reload of the configuration does not change the token.
