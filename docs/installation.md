# Installation

You build BloodyBGP from its source code.

## Before you start

You must have:

- macOS or Linux
- Git
- `curl`
- Blood 0.0.22
- Approximately 6 GB of free memory to build the daemon

TCP MD5 passwords, TTL security, and [system routes](system-routes.md) operate only on Linux.

## Install Blood

1. Download and run the Blood installer:

   ```sh
   curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh &&
     sh install.sh
   ```

2. Add Blood to your `PATH`:

   ```sh
   export PATH="$HOME/.blood/bin:$PATH"
   ```

3. Make sure that the version is correct:

   ```sh
   blood --version
   ```

## Build BloodyBGP

1. Download the source code:

   ```sh
   git clone https://github.com/VahidTa/bloodybgp
   cd bloodybgp
   ```

2. Download the packages:

   ```sh
   blood pkg fetch
   ```

3. Check the code and run the tests:

   ```sh
   blood check
   blood test
   ```

4. Build the daemon and the command-line tool:

   ```sh
   blood build --release bloodybgp.main -o bloodybgp
   blood build --release bldctl.main -o bldctl
   ```

The two programs are now in the current folder. To start them from this folder, write `./` before the name.

## Install the programs

This procedure is optional. It lets you start the programs from all folders, without `./`:

```sh
sudo install -m 755 bloodybgp bldctl /usr/local/bin/
```

## Start the daemon

1. Start the daemon:

   ```sh
   sudo ./bloodybgp --config examples/bloodybgp.json
   ```

2. In a second terminal, make sure that the daemon operates:

   ```sh
   ./bldctl health
   ```

The daemon runs in the foreground. To stop it, push **Ctrl+C**. The daemon then sends a message to each peer and closes the sessions.

If you do not give a configuration file, the daemon uses the default values. It has no peers until you add them.

## Default ports

| Service | Default address |
|---|---|
| BGP | `127.0.0.1:179` |
| HTTP API | `127.0.0.1:8080` |
| gRPC API | `127.0.0.1:50051` |

## Permission for port 179

Port 179 is the standard port for BGP. The operating system usually lets only an administrator use it. Use one of these methods:

- Start the daemon with `sudo`.
- On Linux, give the program the necessary capability. Do this again after each build:

  ```sh
  sudo setcap cap_net_bind_service+ep ./bloodybgp
  ```

  If you also use [system routes](system-routes.md), give the two capabilities together: `cap_net_bind_service,cap_net_admin+ep`.
- For a test, use a port above 1023. The other router must use the same port:

  ```sh
  BLOODYBGP_PORT=1790 ./bloodybgp
  ```

## Update BloodyBGP

1. Stop the daemon.
2. Download the new source code with `git pull`.
3. Run `blood pkg fetch`.
4. Build the two programs again.
5. Start the daemon.
