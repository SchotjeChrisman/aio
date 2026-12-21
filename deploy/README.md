# Deploying AIO

AIO runs on a Linux server (AlmaLinux or Ubuntu) with root podman and Quadlet, systemd and
NetBird. CI builds what the server needs on every push to main:

- `aio-unlock`, one static binary, with its SHA-256, in the `dev` release;
- `aio-deploy.tar.gz` in the same release: this folder's `install.sh` and `units/`;
- the images `ghcr.io/<owner>/aio` (the runner, `app-mail`, `conn-proton`) and
  `ghcr.io/<owner>/aio-bridge` (Proton Mail Bridge), tagged `dev` and with the commit.

New packages on ghcr.io start private. Make both public in the package settings, or run
`podman login ghcr.io` as root on the server before installing.

## What install.sh does

Run as root. It changes only AIO's paths and can run again at any time, which is also how to update:

- downloads `aio-unlock` from the `dev` release, checks its SHA-256 and puts it in `/opt/aio-unlock/`;
- pulls both images;
- writes the Quadlet units `aio-outside.network`, `aio-bridge.container` and `aio.container`
  to `/etc/containers/systemd/`, and `aio-unlock.service` to `/etc/systemd/system/`, with the
  NetBird address (from `wt0`, or `--netbird-ip`) and the image names filled in;
- runs `systemctl daemon-reload` and enables `aio-unlock.service`, the only unit that starts
  at boot. The containers have no install target; the unlock service starts them after it has
  opened the volume. Running containers restart onto the new images;
- with `--address <your Proton address>` while AIO is unlocked: writes the configs of
  `app-mail` and `conn-proton` on the volume, never on the host disk;
- warns if the host has swap, since memory could then reach the disk.

It needs curl, podman, cryptsetup and e2fsprogs; it says which one is missing and does not
install packages.

## First start

```sh
curl -fsSLO https://github.com/<owner>/<repo>/releases/download/dev/aio-deploy.tar.gz
mkdir aio-deploy && tar -xzf aio-deploy.tar.gz -C aio-deploy
sudo aio-deploy/install.sh
```

1. `sudo /opt/aio-unlock/aio-unlock setup`: makes the encrypted volume, asks for the passphrase
   twice, prints the recovery key once (keep it offline) and a pairing code.
2. `sudo systemctl start aio-unlock`.
3. In the AIO client, type the server's NetBird address and the code, and compare the
   fingerprint it shows with the one setup printed.
4. Unlock from the client. The unlock service starts Bridge, then AIO.
5. `sudo aio-deploy/install.sh --address <your Proton address>` writes the mail configs.
6. Open Mail in the client and sign in to Proton.

Other processes go onto the volume with `aio-unlock install <folder>` while AIO is unlocked.
The processes in the AIO image are put back from the image each time the container starts.
