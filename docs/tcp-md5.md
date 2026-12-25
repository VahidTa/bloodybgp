# TCP MD5 passwords

A TCP MD5 password protects a BGP session (RFC 2385). The two routers use the password to sign each TCP segment. A router ignores a segment that has an incorrect signature.

> **Note:** TCP MD5 operates only on Linux. On other systems, BloodyBGP refuses a configuration that has a password.

TCP MD5 does not encrypt the session. BloodyBGP does not support TCP-AO (RFC 5925).

## Before you start

- Agree on a password with the operator of the other router.
- Use a password of 1 to 80 bytes.
- Use a different password for each peer.

## Set a password with bldctl

1. Make a file that contains only the password. The spaces and line ends after the password have no effect.
2. Let only your user read the file:

   ```sh
   chmod 600 peer.key
   ```

3. Add the peer:

   ```sh
   bldctl neighbor add 10.0.0.2 as 65002 --password-file peer.key
   ```

4. Set the same password on the other router.
5. Make sure that the state is `established`:

   ```sh
   bldctl neighbor 10.0.0.2
   ```

`bldctl` reads the password from a file because other users can see the arguments of a command.

## Set a password in the configuration file

Add `auth_password` to the peer:

```json
{ "peer_ip": "10.0.0.2", "remote_as": 65002, "auth_password": "example-password" }
```

> **Caution:** The configuration file contains the password as plain text. Let only the user of the daemon read the file.

The HTTP API accepts the same field in `POST /peers`.

A [peer group](peer-groups.md#passwords) can also have a password. It applies to the peers and the dynamic neighbors of the group.

## Change or remove a password

1. Write the new password to a file.
2. Change the password of the peer:

   ```sh
   bldctl neighbor update 10.0.0.2 --password-file new.key
   ```

3. Change the password on the other router immediately.
4. If you use a configuration file, change `auth_password` in the file also.

To remove the password, use this command:

```sh
bldctl neighbor update 10.0.0.2 --no-password
```

As an alternative, change the configuration file and use `bldctl config reload`.

BloodyBGP resets the session when the password changes. The session stays down until the two routers have the same password.

## Read the configuration

BloodyBGP never shows a password. The API and `bldctl config show` give only the field `auth_password_set`.

If you reload a configuration that BloodyBGP exported, each peer keeps its password. A daemon that does not know the password refuses this configuration. In that condition, add `auth_password` to the file.

## If the session does not start

The kernel ignores segments with an incorrect signature. Thus, BloodyBGP cannot show a special error for an incorrect password. The peer stays `idle` or `active`.

1. Compare the passwords on the two routers.
2. Make sure that `peer_ip` is the address that the other router uses.
3. Read the MD5 counters of the Linux kernel:

   ```sh
   nstat -az | grep MD5
   ```

| Counter | Meaning |
|---|---|
| `TcpExtTCPMD5NotFound` | The segment had no signature, but the peer has a password |
| `TcpExtTCPMD5Unexpected` | The segment had a signature, but the peer has no password |
| `TcpExtTCPMD5Failure` | The signature was not correct |

If the kernel refuses the password, BloodyBGP does not start an unprotected session. The line `Last error` gives the cause.
