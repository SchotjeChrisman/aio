# AIO spec (draft)

Draft of 2026-12-17, written by Claude from `DESIGN.md` at the user's request ("Draft the spec,
critic checks"), revised the same day after four critic passes; the fourth found nothing high, and its
findings are fixed here without a fifth pass (the user's choice). `DESIGN.md` holds the
decisions and wins where the two disagree. This file fills in the items "Open, for the
spec" left. Everything here not traced to a decision is Claude's spec choice, not yet seen
by the user; the decisive ones are marked "(spec choice)". Numbers in brackets are decisions in
`DESIGN-notes-2026-12-14.md`; "Rule n" is a rule in `DESIGN.md`'s "Rules that must hold".

## 1. Processes, users and paths

On the host (outside the volume, readable before unlock):

| Path | What | Owner |
|---|---|---|
| `/opt/aio-unlock/` | the unlock service binary and its settings | root |
| `/var/lib/aio-unlock/attempts.json` | wrong-passphrase counter and last failure; reset on a successful unlock | root |
| `/var/lib/aio-unlock/server.key` | the server's TLS private key (the user, 2026-12-17: it stays outside the volume, because the unlock service needs it before unlock) | root, mode 0600 |
| `/run/aio-unlock/first-device-code.json` | a first-device code made on the console, until the running service takes it over; on tmpfs, so a code never reaches the host disk (the user, 2026-12-21: codes stay out of logs and files) | root, mode 0600 |
| `/var/lib/aio-unlock/shared/` | `devices.json` (paired devices: name, certificate SHA-256 fingerprint, state, added), `failed.json` (failed unlock attempts while locked: device, time) and `server.crt` (the server's self-signed certificate, valid 20 years) | root, mode 0644 (nothing secret); the folder is bind-mounted read-only into the AIO container, so atomic replaces stay visible |
| `/srv/aio/volume.img` | the LUKS2 image, a sparse file of 200 GB to start (spec choice) | root |

After unlock the volume is mounted at `/srv/aio/data`. Its top folder is root's; each folder in it is
bind-mounted only where it belongs:

| Folder on the volume | Owner on the host | Mounted into |
|---|---|---|
| `aio/` | uid 200000 (the AIO container's root) | the AIO container, as `/aio` |
| `outside/bridge`, `outside/signal-cli`, `outside/radicale` | that container's mapped root (300000, 400000, 500000) | its own container only |
| `bridge-socket/` | Bridge's gRPC socket, `grpcServerConfig.json` (port, TLS certificate, server token) and `imap-cert.pem`; uid 300000, group host gid 600001, mode 2770 (setgid, so the files Bridge makes in it take that group; spec choice); gid 600001 is mapped into both containers as gid 65536 | the Bridge container (`/run/bridge-socket`) and the AIO container (`conn-proton` only, by group: the runner starts it with that group through `--process-group conn-proton=<gid>`, set by the deployment, never by a manifest) |
| `signal-socket/` | uid 400000, group host gid 600000, mode 0770 | the signal-cli container and the AIO container (5.2's `conn-signal` only, by group) |
| `container-logs/` | root | none; conmon writes the containers' output here, read on the host only |

Inside `aio/`:

| Path in `aio/` | What | Readable by |
|---|---|---|
| `keychain.json` | all secrets, keyed by process name | runner |
| `runner/` | applied action ids, prepared actions, uid map, `server.key` (a copy the unlock service writes and chowns to uid 200000, mode 0600, at each unlock, for the runner's TLS) | runner |
| `processes/` | one folder per app, connector, agent and search process (5.2), with `processes/.staging/` on the same file system for installs | runner |
| `spool/<name>/` | files a process hands to the runner or gets from it (5.1) | that process and the runner |
| `run/ready` | written by the runner when every process has registered or is marked failed (5.2), as `{"failed": [names]}`; deleted by the unlock service after mount, before it starts the units, and by the runner when it starts | runner, read by the unlock service |
| `run/failed.json` | the failed unlock attempts moved here at unlock, with the devices that have seen them | runner |
| `apps/<name>/` | the app's copy (SQLite, WAL mode) | that app |
| `connectors/<name>/` | the connector's state (cursors, linked-device keys, ids seen) | that connector |
| `search/` | the tantivy index | `search` |
| `agent/` | conversations, spending ledger | `agent` |
| `files/` | attachments by content hash | runner |
| `logs/` | AIO's own logs, rotated daily and kept 30 days | runner |

Durability, since backups are only as consistent as a crash: every SQLite store (app copies,
`runner/actions.sqlite`, the agent ledger, connector records, whatsmeow's store) runs in WAL
mode with `synchronous=FULL`; `keychain.json` and every other plain file is written to a
temporary file, fsynced, renamed into place, and its folder fsynced. The tantivy index may
be lost: if it does not open, `search` starts empty and asks every app for `index.rebuild`.
Bridge, signal-cli and Radicale keep their own stores their own way; whether each survives
a sudden stop is to verify, and a loss means re-syncing (Bridge, Radicale's clients) or
re-linking (Signal).

Host traces (Rule 1): nothing of AIO's is written to the host outside `volume.img`.
- Every Quadlet unit has `ReadOnly=true`; each program's writable paths are either a folder
  on the volume (Bridge's cache, whatsmeow's media, upload staging in `files/.staging/`) or
  a size-limited `Tmpfs=` in memory (`/tmp` and the JVM's `java.io.tmpdir`, 256 MB each).
- Container output goes to the volume, never to the host journal: `LogDriver=k8s-file`
  with the log options `path=` under `container-logs/` and `max-size=10mb` (passed as
  `PodmanArgs=--log-opt=...`, since Ubuntu 24.04's podman 4.9 has no `LogOpt=` key).
- Failed unlock attempts (device, time) also stay outside the volume, as the device list
  does; they hold no content (reading of Rule 1).
- The host VM runs without swap (spec choice; encrypted swap with a random key at boot is
  the alternative), so memory and tmpfs never reach the disk.
- The unlock service logs states and errors, never the passphrase, a pairing code (the user,
  2026-12-21) or a path inside the volume's content.

Users in the AIO container (spec choice): the containers are system Quadlet units (root's
podman), each with a fixed `UIDMap=`/`GIDMap=` range of 65536 on the host (AIO from 200000,
Bridge 300000, signal-cli 400000, Radicale 500000), so each container's root is an
unprivileged host uid that stays the same across starts. `aio-unlock setup` makes each
container's folders on the volume and chowns them to its mapped ids.

Networks (spec choice): Bridge and Radicale sit on a podman network `aio-outside` with the
AIO container; both require a login (Bridge's generated password, Radicale's htpasswd)
whose secrets only `conn-proton` and `conn-radicale` hold (Rule 4). signal-cli runs its
JSON-RPC on a Unix socket only, never TCP, in `signal-socket/`, whose group is host gid 600000,
mapped into the AIO container as group `signal`, which only `conn-signal` gets; it has no
login of its own, so the socket's permissions are its lock. The AIO container publishes
the runner only on the NetBird address (`PublishPort=<netbird ip>:8443:8443`); the unlock
service runs on the host and is ordered `After=` the NetBird unit and binds with
`IP_FREEBIND`, so it starts even before the interface is up. The root unlock
service starts the units with `systemctl start`. The runner runs as the container's root: it is the trust anchor anyway (it holds the
keychain). It assigns each process a numeric uid of its own on first start (from 20000,
recorded per process name in `runner/uids.json`), so no Unix user has to be created when an
app is added; a manifest cannot choose it. Each process's socket `/run/aio/<name>.sock` is
owned by that process's uid, mode 0600; the runner reaches it as root.

## 2. Unlock service

A small Rust program on the host, run by systemd as root. States: `locked`, `unlocking`,
`unlocked`.

- Listens only on the NetBird address, port 7443, with mutual TLS using `server.crt` and `server.key`; a
  certificate not active in `devices.json` fails the handshake, as `DESIGN.md` says.
- A second listener, port 7444, is open only while a pairing code is valid. It accepts any
  client certificate and answers only `POST /v1/pair`; it closes when the code is used,
  expires or dies.
- Limits on both: request headers within 10 s, bodies at most 4 KiB, idle connections
  closed after 60 s, at most 8 connections at a time.
- On start the service checks for an open `aio` LUKS mapping and a mounted volume; if both
  are there it starts the units again (`systemctl start` is idempotent), waits for
  `run/ready` and is `unlocked`, so a restart or a crash mid-unlock never leaves AIO open
  but not running.
- TLS session tickets and resumption are off on 7443 and on the runner's 8443, so every
  connection checks the device list again.
- `GET /v1/state`: `{"state", "failed_attempts": [{"device", "at"}]}`. A client that finds
  the runner unreachable asks here; `locked` makes it draw its own passphrase prompt (the
  prompt is never in a screen description) and list the failed attempts.
- `POST /v1/unlock {"passphrase"}`: one at a time; a second request while `unlocking` gets
  409. The passphrase goes to `cryptsetup open --key-file=-` on stdin, never in argv or a
  log. Then `mount` and `systemctl start` of the Quadlet units: Radicale, Bridge,
  signal-cli, then AIO (after deleting a stale `run/ready`). Answers when `run/ready` appears, at most 120 s, else
  `{"state": "unlocked", "warning": "runner not ready"}`. Before starting the units it
  writes a fresh copy of `server.key` into `runner/`. The passphrase is sent to
  cryptsetup with no trailing newline, the same way at setup and unlock. Only exit code 2
  together with "No key available with this passphrase" counts as a wrong passphrase;
  other failures are reported as errors. A try during the wait is answered 429 with
  `Retry-After`.
- Free space: if the host file system holding the sparse image has less than 10 GB free,
  `/v1/state` carries a warning and the runner shows it, since a full host disk would fail
  writes inside the volume.
- Wrong passphrase: the wait before the next accepted attempt doubles from 1 s to 15 min,
  kept in `attempts.json` so a restart does not reset it. Each failure is added to
  `shared/failed.json`. While locked, every client that shows the locked screen polls
  `/v1/state` every 30 s and lists the failures; nothing can push while AIO is locked. At
  unlock the service moves the list into `run/failed.json` and empties `shared/failed.json`;
  the runner then tells every paired device on its next connection, once per device.
- Devices, directly with the paired device, never through the runner, which has no
  control over the server: `GET /v1/devices` (the paired and waiting devices: name,
  fingerprint, state, added; the user, 2026-12-21), `POST /v1/pair-code` (a paired device asks
  for a code for a new device), `GET /v1/pair-code/<code>` (that device waits here for the new device),
  `POST /v1/devices/<fingerprint>/confirm`, `DELETE /v1/devices/<fingerprint>`.
  The runner only reads `devices.json` and, on a change, closes the connections of
  certificates no longer in it.
- Console commands (root on the host):
  - `aio-unlock setup`: makes the image, asks for the passphrase twice, adds a second
    LUKS2 key slot with a random recovery key printed once, makes `server.crt` and `server.key`, and prints
    a pairing code with the server fingerprint.
  - `aio-unlock pair-code`: a new first-device code at any time, for when no paired device
    is left.
  - `aio-unlock recover`: opens the volume with the recovery key and sets a new passphrase.
  - `aio-unlock grow <size>`: grows the image and the LUKS2 container and file system.
- After a host restart the service starts `locked`; it never starts AIO by itself. There is
  no lock button; a host restart locks.

## 3. Pairing and certificates

No certificate authority: each device makes its own key and a self-signed certificate, and
pairing records its fingerprint (spec choice; removal is deleting a line). Dart's
`X509Certificate` exposes `der` but no SHA-256, so the client hashes `der` itself.

- One pairing code exists at a time; a new one replaces the old. Port 7444 accepting any
  certificate while a code is valid is a spec choice (`DESIGN.md` says unpaired devices
  are refused at connect).
- A pairing code is 10 characters of base32 (50 bits), valid 10 minutes for the first device
  and 5 minutes otherwise, and dies after 5 wrong tries. Anyone on NetBird could kill a code
  that way; NetBird holds only the user's devices, and the user then makes a new one (accepted).
  A used code can no longer pair, but stays readable on `GET /v1/pair-code/<code>` until the
  new device is confirmed or the code's time runs out; an unconfirmed waiting fingerprint
  is then dropped. Device certificates are valid 20 years.
1. First device: the user types the address and the code printed by `aio-unlock setup` or
   `aio-unlock pair-code`. The client shows the fingerprint of the server it reached; the user
   compares it with the one on the console and confirms. Only then does it send `POST
   /v1/pair {code, name}` to port 7444. The device's fingerprint is added and active.
2. Later devices: on a paired device the user opens "Add device"; that device asks the unlock
   service for a code and shows a QR code with the address, the code and the server
   fingerprint, so the new device checks the server with no trust on first use. The QR code
   holds one URI, `aio://pair?server=<host:port>&code=<code>&fingerprint=<64 hex>`, its
   query values percent-encoded, with `server` the runner's address as the client keeps it;
   the same three are shown as text beside it, to type on a device that cannot scan
   (spec choice). The new device pairs; its fingerprint is added as waiting. The paired
   device, waiting on `GET /v1/pair-code/<code>`, then shows "Add <name>?" with the first 8
   characters of the new fingerprint, which the new device shows too; the user's confirm
   there calls `confirm`.
   Until then the new device fails the handshake like any unpaired one.
3. Removing: any paired device calls `DELETE`. The unlock service drops the fingerprint;
   the runner closes the removed device's open connection.
4. Any paired device may unlock (decision of 2026-12-17).
5. The device's TLS private key is stored encrypted with the device key-store key and
   loaded into Dart's `SecurityContext` as bytes (Transport, `DESIGN.md`). The server is
   checked by its pinned fingerprint in `badCertificateCallback`.

Rule 6, read for this design: a certificate not active in `devices.json` fails the
handshake on the runner and on port 7443; port 7444 answers only a pairing attempt, and only
while a code is valid.

## 4. Client link

One WebSocket over mutual TLS to the runner at `wss://<netbird address>:8443/v1/ws`, plus
plain HTTPS on the same port for files. The runner requires a certificate in
`devices.json` at the handshake, and takes at most 16 connections. It serves the same
certificate (`server.crt` with its key copy) as the unlock service, so the client pins one
fingerprint. Messages are JSON, one per WebSocket text frame. Every
message has `type`; requests also `id` (UUIDv7, made by the sender).

Client to runner:

| type | body | answer |
|---|---|---|
| `hello` | `client_version`, `protocol` (major), `catalog` (integer), `saved`: screen ids with versions | `welcome` |
| `open` | `screen` (app + route + params) | `screen` or `patch` |
| `close` | `screen` | none |
| `action` | `id`, `screen`, `action` (name), `params`, `base` (version of the item it acts on, for clash rules) | `result` |
| `confirm` | `prepared` (id of a prepared action) | `result` |
| `ask` | `id`, `conversation`, `text`, `context` (screen id) | `agent` messages |

Runner to client:

| type | body |
|---|---|
| `welcome` | `runner_version`, `protocol`, `refused` (if the protocol major differs: the client draws its own "Update AIO" screen), failed unlock attempts this device has not seen yet |
| `apps` | every registered app: name, title, glyph, badge; sent after `welcome` and on every change, for the drawer and the sidebar |
| `screen` | a full screen document (5.4) with `version` |
| `patch` | `screen`, `from` version, `to` version, RFC 6902 operations |
| `result` | `id`, `status`: `done`, `refused` (with `reason`), `failed` (with `reason`), `unknown` (see 7.2) |
| `notify` | `title`, `body`, `screen` to open, `app` |
| `agent` | streamed answer parts for an `ask`: text, steps, sources, an agent screen, or a prepared action's confirm card |
| `needs_user` | `app`, `account`, `step` (see 8.6); the client shows it as a notification (desktop: a `Toast`) |

- Several clients: the runner keeps, per connection, the screens it has open. When an app
  reports a change, it sends the whole new screen; the runner compares it with the last
  version it sent with `json_patch::diff` (crate json-patch 6.0.0) and sends that `patch`
  to every connection that has that screen open; a client that missed versions gets a full
  `screen`. Apps never write patches (the user, 2026-12-17: "Runner compares").
- Rule 9 and patches: a client whose catalog lacks an element type of a screen gets only
  full, filtered `screen` messages for that screen, never patches.
- Files: `GET /v1/files/<id>` (with `Range`) and `POST /v1/files` (returns an id). The id
  is the content's SHA-256. Attachments in screens are references `{file, name, size,
  type}`.
- Limits: a WebSocket message is at most 16 MiB; an upload at most 2 GB; each connection's
  send queue holds at most 1000 messages, and a client that falls further behind is
  disconnected and gets full screens when it reconnects.
- Keep-alive: WebSocket ping every 30 s from the client. On Android the same socket is held
  by a foreground service with its permanent "AIO is running" notice [21].

## 5. Runner, apps and connectors

### 5.1 Envelope

Newline-delimited JSON on each process's Unix socket. One envelope for runner-to-app and
app-to-connector (through the runner) [30]:

```json
{"v": 1, "id": "0193...", "kind": "request", "from": "app-mail", "to": "conn-proton",
 "type": "mail.sync", "body": {...}}
```

- `from` is set by the runner from the socket the line arrived on (the peer's uid, read
  with `SO_PEERCRED`, maps to the process name); a process's own `from` is overwritten.
- `kind`: `request`, `response` (carries `reply_to`, and `body` or `error`), `event` (no
  answer).
- `error`: `{code, message, retry}` with codes `not_found`, `refused`, `invalid`,
  `unavailable`, `timeout`, `needs_user`, `internal`.
- Files never travel inside a line. A process writes a file into its `spool/<name>/` and
  sends `file.put {path, name, type}`. The runner opens the path with `O_NOFOLLOW`, refuses
  anything but a regular file inside that process's own spool, copies it while hashing into
  a runner-owned entry in `files/`, deletes the original and answers the id. `file.get {id}` makes the runner place a read-only copy in the
  process's spool and answer the path. The access rules (5.2) decide which files a process
  may get: those named in the request it is serving.
- Limits: a line is at most 16 MiB; a
  request is answered within its action's declared timeout, 30 s by default, else the
  runner answers `timeout`. A process that sends an over-long line is disconnected and
  restarted. Each process's send queue holds at most 1000 messages; a process that stops
  reading is restarted.
- `v` is the protocol major. The runner refuses to register a process with another major.
  Minor changes only add optional fields; readers ignore unknown fields, and enums carry
  an "unknown" case (a conformance fixture sends an unknown value to every generated
  reader; if quicktype's Dart throws on it, those fields become plain strings).
- The types live in the `aio-protocol` crate; schemars writes `protocol.schema.json`,
  committed; quicktype generates the Dart and Go types from it at build time.

### 5.2 Registration and manifests

Each process is a folder `processes/<name>/` on the volume with a binary and
`manifest.json`. The user installs one with `aio-unlock install <folder>` on the host console
(root, AIO unlocked), which copies it into `processes/.staging/`, chowns it to uid 200000
and renames it into place. The processes a release ships (milestone 2: `app-mail`, `conn-proton`)
are in the AIO image instead, and the container installs them the same way each time it starts,
before the runner, when one is missing or differs from the image's, so a new image updates them
and an install of one by hand lasts until the next start (spec choice):

```json
{"name": "app-mail", "kind": "app", "app_kind": "mail", "command": ["./app-mail"], "protocol": 1}
{"name": "conn-proton", "kind": "connector", "serves": "mail", "command": ["./conn-proton"], "protocol": 1}
```

- Kinds: `app`, `connector`, `agent`, `search`. The process name is the folder name. The
  agent also registers screens like an app: its settings (model key, models, prices, the
  monthly cap) are its own screens, so it stores its own key.
- The runner watches the folder; a new folder is started without a runner restart, a
  removed one is stopped (Rule 8). A folder is installed by copying it into
  `processes/.staging/` and renaming it into place, never by copying into place, so a half-copied binary never starts. An update replaces
  the folder the same way; the runner restarts that process alone.
- On start the process sends `register`: version, protocol, and for an app its action
  declarations (5.3), screen routes, widgets (5.5) and the name of its glyph in the
  client's glyph set; for a connector its accounts. The runner checks the name against the
  socket.
- Secrets: `keychain.json` is keyed by process name. A process reads and writes only its
  own entries with `secret.get {key}` and `secret.put {key, value}` (a connector stores the session it got
  from linking; the agent's model key is put by the settings screen through the runner).
  The entry is always the sender's, named by its socket; a body with any other field (such as
  another process's name) is refused `invalid` (Rule 4). A put rewrites `keychain.json`
  atomically (1, durability), mode 0600, and never over a file it could not read.
- Access rules: an app may call only connectors whose `serves` is its `app_kind`; a
  connector answers and sends events only to apps of its kind; the agent may call
  `search.query`, read actions and `prepare`; only apps may send `index.put` and
  `index.delete`. Anything else is refused and logged [30].
- Crashes: the runner restarts a crashed process after 1 s, doubling to 60 s, for as long as
  AIO runs; requests to it meanwhile get `unavailable` at once (Rule 7: another process's
  requests are answered within 1 s while one crashes or hangs). A process that has not
  registered within 30 s of its first start, or crashed 3 times before registering, is
  marked failed for `run/ready` and keeps being restarted; the runner shows the failure.
  `run/ready` waits for the processes started at launch only (the 30 s run from the
  first starts); a folder removed meanwhile is not waited for. It is written once per runner
  start, atomically.
- Logs hold each envelope's metadata (type, from, to, id, timing, error code), never
  bodies, secrets or content (spec choice).
- `notify {title, body, screen}` is an event an app sends to the runner, which passes it
  to every connected client.
- `app.opened {app}` is an event the runner sends to `app-home` each time a client opens an
  app's screen, so Home can rank the suggested apps.

### 5.3 Actions

An app declares each action once [8]:

```json
{"name": "mail.send", "effect": "change", "queueable": true, "clash": "apply",
 "timeout": 60, "params": {"$ref": "#/defs/MailDraft"}, "describe": "mail.describe_send"}
```

The compose screen's Send also passes `typing` (`{to, cc, bcc}`), what is still typed in each
Recipients field: a mail address there is sent to as if picked, any other text refuses the send
("Pick or finish the address in To.") (the user, 2026-12-21). It is not part of `MailDraft`.

- `effect`: `read` (reading or navigating) or `change`. The mark comes only from this
  declaration (Rule 3).
- `queueable`: may wait in the outbox. `clash`: `apply`, `skip_if_gone`,
  `refuse_if_changed` (7.3).
- `secret` (default false): the params hold secrets, such as the Proton sign-in's password
  and codes (the user, 2026-12-21: "Never store them"). The runner keeps a secret action's
  id, state and result, never its params (not in `actions.sqlite`, not in logs), and never
  forwards it again after a restart (7.2). An action of an app that has not registered since
  the runner started counts as secret, since its declaration is not known yet.
- `describe`: for a change, the app's read action that lays out a confirm card: a list of
  `{param, label, format}`, where `param` is a JSON pointer into the params and `format` is
  `text`, `people`, `date`, `files` or `list`. `people` always shows each full address,
  never a display name alone; `text` shows the whole value, scrolling, with invisible and
  bidirectional control characters drawn as visible marks. The app supplies only labels and formats;
  the runner reads every value from the stored params itself. A leaf is any value that is
  not a non-empty object or array, so empty lists and nulls count ("Bcc: none"). Every leaf
  must be covered by its own pointer or by a parent pointer with format `list`, which shows
  every element beneath it; the root pointer is not allowed. The runner refuses to prepare
  an action whose layout leaves a leaf out.
- Built-in read actions: `navigate` (open a screen), `back`, `open_file`.

### 5.4 Screens

A screen document, in json-render style (`root`, flat `elements`, `state`, `$state`,
`$bindState`, `visible`, RFC 6902 patches) with AIO's own additions:

```json
{"screen": "mail/thread/42", "version": 7, "catalog": 1, "root": "page",
 "state": {"thread": {...}, "reply": {"text": ""}},
 "elements": {
   "page": {"type": "Screen", "props": {}, "children": ["header", "cards", "composer"]},
   "header": {"type": "Header", "props": {"place": "App", "title": {"$state": "/thread/subject"}}},
   "cards": {"type": "List", "props": {"items": {"$state": "/thread/mails"}, "template": "mail"}},
   "mail": {"type": "Mail", "props": {"from": {"$item": "/from"}, "body": {"$item": "/body"}}},
   "composer": {"type": "Composer", "props": {"value": {"$bindState": "/reply/text"}},
                "on": {"submit": {"action": "mail.send", "params": {"reply_to": {"$state": "/thread/id"}, "text": {"$state": "/reply/text"}}}}}
 }}
```

- `on`: event name to `{action, params}`; params may use `$state` and `$item`.
- `Embed {screen}` places another screen inside this one (Home's widgets); the client opens
  it as its own screen subscription.
- The catalog is the approved Components page. Catalog 1 holds the component sets of
  `aio.figcraft` except the design-only `App glyph`, plus the layout elements `Screen`,
  `Column`, `Row`, `List` (repeats `template` over `items`), `Embed` and `Text`. Each component's
  props are its figcraft properties and texts.
- App glyphs: the client ships a large set of two-tone glyphs drawn up front (decision of
  2026-12-17); screens name a glyph. The set holds about 60 glyphs: the 12 drawn so far
  and about 48 more, named by the kind of app ("Weather", "Recipes"), like the first 12
  (the user, 2026-12-17: "About 60", "By app kind"). All 48 new ones were drawn and approved
  by the user on 2026-12-17; DESIGN.md lists their names. More come in later client releases. A name the
  client's set lacks draws a plain tile in the glyph's place.
- `catalog` is one integer. The client sends its catalog in `hello`. Before sending a
  screen or patch, the runner checks every element type against that catalog; an element
  the client lacks is replaced by a `Notice` "Update AIO to see this" (Rule 9; such a client gets
  full screens, never patches; see 4).
- Mail bodies: the `Mail` component draws sanitised HTML with remote images blocked until
  the user taps "Load images" on that mail (decision of 2026-12-17).
- Agent screens use the same format with a smaller allow-list (spec choice): display
  components only (Text, Card, Metric, Table, List row, Mail row, Event row, Link chip,
  Sources, Answer, Details, Divider, Section heading, Image from a file id), no inputs, no
  `Confirm card`, no `Button` other than navigation, no external URL and no remote image.
  The runner scans every string in an agent screen, and the whole text streamed so far for
  each answer (so a URL split across parts is caught), for URLs (any scheme but AIO's own
  screen links) and for markdown image or link syntax; `Answer`
  and `Text` render plain text, never markdown links or images. The runner rejects an
  agent screen or stream part that uses another component, contains such a string, or
  whose `on` handler names an action not declared `effect: read` (Rule 3: "references" means appears as
  `action` in an `on` handler); the agent gets the error back and may retry.

### 5.5 Home

Home is an app like the others, `app-home`, which draws the greeting, the widgets the user
configured, the suggested apps and the ask field (phone) or the sidebar's Home (desktop).
Apps offer widgets by declaring them in `register` (a route drawn at widget size and its
options); `app-home` lists them in "Edit widgets" and places each chosen one with `Embed`.
Suggested apps are ranked from the `app.opened` events `app-home` receives. The drawer and the sidebar list every registered app with its
glyph.

### 5.6 Inside an app

Decided with the user on 2026-12-17; `DESIGN.md`, "Inside an app", holds the reasons.

- Every app is built on the `aio-app` crate, which handles the socket, `register`, request
  routing, open screens and migrations. An app supplies its migrations, action handlers
  and one function per screen route.
- Screen messages: the runner sends `screen.open {route, params}` (answered with the whole
  document) and `screen.close`; the app sends the event `screen.update {screen, document}`.
  After each committed write, `aio-app` runs every open screen's function again and sends
  each result; the runner diffs it (4) and drops it if unchanged.
- Screens are written with typed component structs from `aio-protocol`, one per catalog
  component, exported through schemars to the Dart client.
- SQLite through rusqlite 0.44.0; numbered forward-only migrations tracked in `PRAGMA
  user_version`; an app refuses to start on a newer schema than it knows.
- Connector events carry no content: the app syncs with its cursor and stores the
  changes and the next cursor in one transaction.
- One repo, one Cargo workspace, folders by feature (`protocol/`, `app-kit/`, `runner/`,
  `unlock/`, `apps/<kind>/`, `connectors/<service>/`, `agent/`, `search/`, `client/`).
- Handlers run concurrently on tokio. Writes go through one SQLite connection, one
  transaction at a time; screen functions read through their own connections. A handler
  calls its connector before it writes and never holds a write transaction across a wait.
- Tests: `aio-app`'s test kit runs an app in-process against a fake runner, a temporary
  SQLite file (an in-memory database belongs to one connection and has no WAL) and
  scripted connectors, with insta snapshots of screen documents.

## 6. Data in the apps

- Each app's copy is SQLite in WAL mode (survives a sudden stop, so Proxmox backups are
  usable).
- Keeping in step, per connector:
  - Proton mail: IMAP through Bridge, IDLE for new mail plus CONDSTORE/QRESYNC if Bridge
    offers them (to verify), else a full flag check every 15 min.
  - Radicale: WebDAV `sync-collection` with sync tokens, polled every 5 min and after each
    own change.
  - Signal: signal-cli in JSON-RPC daemon mode, events pushed.
  - WhatsApp: whatsmeow's event stream.
- Everything is kept (decision of 2026-12-17); a message deleted on the phone stays in AIO
  and is marked "deleted for everyone" when the service says so. The volume grows with it;
  `aio-unlock grow` enlarges it.
- Search: each app sends `index.put {doc, app, account, kind, title, text, people, date,
  screen}` and `index.delete {doc}` through the runner to `search` on every change.
  `index.rebuild {app}` asks one app to resend everything. The agent searches with
  `search.query` like the client.

## 7. Actions in detail

### 7.1 Agent changes and confirmation (Rule 2)

The agent model judges whether the user's prompt asked for a change; the runner cannot read
intent, so the confirm card is the lock (the user, 2026-12-17).

1. The agent calls `prepare {action, params}`.
2. The runner checks that the action is a declared `change`, links it to the user's latest
   `ask` in that conversation itself, stores the prepared action (id, app, action, params,
   ask, made at, state `waiting`) in `runner/actions.sqlite`, calls the action's `describe`
   (5.3), draws the `Confirm card` itself from that layout and the stored params, with the
   first line of the linked ask ("From your request: ...") and sends it inside the
   `agent` stream. Agent screens cannot contain a `Confirm card` (5.4), so the only card
   is the runner's.
3. Confirmation means: a `confirm {prepared}` message over a paired device's WebSocket
   within 15 minutes of preparing. The runner accepts `confirm` from client connections
   only, never from a process socket. In one transaction it moves the prepared action from
   `waiting` to `running` and inserts its action row as `received` (7.2), so a crash after
   it is replayed like any received action, so a repeated `confirm` (after a dropped connection) gets
   the stored result and never runs it twice. Then it runs the stored action as an action
   with the prepared id, not anything the agent sends later.
4. A prepared action not confirmed within 15 minutes expires.

### 7.2 Applied once (Rule 5)

- The client makes the action id (UUIDv7). The runner inserts each id into
  `runner/actions.sqlite` (unique key) with state `received` before forwarding it, then
  `forwarded`, then the result. A second arrival of the same id, from any client, waits for
  and gets the stored result. After a runner restart, rows still `received` or `forwarded`
  and under 24 hours old are forwarded again; the connector's own record (below) makes that
  safe. Older ones become `unknown`, so nothing stale goes out without the user (7.3). A
  `secret` action (5.3) is stored without its params, so a row of one left `received` or
  `forwarded` becomes `unknown` at once and the user sends it again. A `change` that
  ends in `timeout` or a connector crash is reported `unknown`. Ids are kept for good (spec
  choice: a row per action is small, and outbox items never expire).
- The connector receives the id as an idempotency key and keeps its own record. "Applied"
  means the outside service accepted it (SMTP 250, CalDAV 201/204, Signal or WhatsApp send
  acknowledged). Before calling the service the connector writes `id: started`; after,
  `id: done` with the result. A repeated id returns the stored result, so a runner crash
  after the connector's `done` is safe. A crash between `started` and `done` leaves
  `started`: a repeated id whose record is `started` is answered `unknown`, never sent
  again. The runner reports `unknown` and never retries by itself; the client shows
  "Unsure if sent" with "Check" and "Send again" (a new id).
- A change an app makes in its own copy without a connector (a Home widget layout, a
  setting) records the id in the same SQLite transaction as the change, so it applies once.
- Connectors built with the test feature read `AIO_FAULT=after_send` and exit after the
  outside service accepted the action and before writing `done`; the runner built with it
  reads `AIO_FAULT=before_forward` and exits after writing `received`, for test 5. The runner and
  connectors built with the test feature also take `AIO_CLOCK_OFFSET`, so tests can move
  time (15-minute expiry, delays).

### 7.3 Outbox

- Only `queueable` actions wait. Each carries `base`, the version of the item it acts on.
- Clash policies: `apply` (sending a mail or message: always goes out), `skip_if_gone`
  (archive, delete, mark read of an item that no longer exists: `done`, nothing to do),
  `refuse_if_changed` (edit an event or contact whose version moved: `refused` "changed
  meanwhile", the edit stays for the user to redo).
- Lifetime (decision of 2026-12-17): never expires. After 24 hours a queued card says how
  old it is, and before sending anything older than 24 hours the client asks once.

### 7.4 Instant results

The client applies a change to its saved screen at once and keeps the change until the
`result`; `refused` or `failed` rolls it back and shows a `Toast` with the reason.

## 8. Connector contracts

Every call carries `account`. Sync calls take a `cursor` and return changes and the next
cursor.

1. Mail: `folders`, `sync {folder, cursor}`, `message {id}` (headers, body, attachment
   refs), `attachment {message, part}` (to a file id), `send {draft}`, `move`, `flag`,
   `delete`. Event `mail.new`.
2. Calendar: `calendars`, `sync {calendar, cursor}`, `put {calendar, event, base}`,
   `delete {event, base}`, `import {calendar, ics file}`.
3. Contacts: `books`, `sync {book, cursor}`, `put`, `delete`, `import {book, vcf file}`.
4. Chat: `conversations`, `sync {conversation, cursor}`, `send {conversation, text,
   files}`, `react`, `mark_read`, `attachment`. Events `chat.message`, `chat.receipt`.
5. Every connector: `status` (connected, needs the user, error) and `link`/`unlink` of an
   account.
6. `needs_user` event: `{account, step}` where step is `qr {payload}` (Signal, WhatsApp
   linking), `code {label}` (a 2FA code), `login {fields}` (Proton), plus an optional
   `problem` in plain words. The app draws it with
   normal components and the runner sends a notification and a badge (decision 8): for a new
   step, or a step other than the one waiting for that connector and account, it sends every
   client the `needs_user` message (4), which is the notification, and sets the badge `Due`
   on each app the event reached in `apps`; the same step sent again notifies no one. The
   step is gone, and the badge cleared, when the connector answers an app's
   `link {account, answers}` with `{}` (no `next`); an answer with a `next` step replaces the
   waiting step without a new notification, since the user is already on it. A removed
   connector's steps are dropped; a runner restart forgets them, and the connector sends
   its step again when it starts (spec choice: the link answer, since it needs no new
   event).
7. Proton Bridge without a screen: Bridge v3.27.2 has a `--grpc` mode, the service its own
   GUI talks to, with `Login`, `Login2FA` and `Login2Passwords` calls, TLS and a token in
   `grpcServerConfig.json`. The Proton connector drives sign-in through it, so the login
   step is an AIO screen (spec choice; to verify that `--grpc` runs without the GUI;
   `--cli` and `--noninteractive` also exist).
8. Moving calendar and contacts from Proton: the user exports `.ics` and `.vcf` from Proton's
   web app once; AIO's Calendar and Contacts apps import them through `import`.

## 9. Agent

- Adapters: the Anthropic Messages API and the OpenAI-compatible `/v1/chat/completions`
  with tools (Ollama, Mistral, OpenRouter, others by base URL).
- Default models: Claude Sonnet 5.5 (`claude-sonnet-5-5`) for answers, Claude Haiku 5.5
  (`claude-haiku-5-5`) for cheap steps such as titles. OpenAI-compatible: the model the user
  enters.
- Tools it gets: `search.query`, the read actions of every app (as tools from their
  declarations), `show` (an agent screen, 5.4), and `prepare` (7.1). Content read from
  mail or chat is passed as data inside a block whose delimiter is random for each call,
  so mail text cannot close it [7].
- Step limit: 20 tool calls per question, then it answers with what it has.
- Agent requests are not queued offline [10]: without a connection the ask field says so
  and sends nothing.
- Spending: every model needs prices per million input and output tokens, entered by the user
  in settings (spec choice: prices change, so AIO ships none). A model without prices
  cannot be used, unless the user marks its provider "local" (Ollama), which counts as free.
  The ledger in `agent/` adds each answer's reported usage; past the monthly cap, `ask` is
  refused with the amount spent. Until the user sets a cap, `ask` to a paid model is refused.
  The agent panel shows what is spent this month against the cap.
- Conversations are stored in `agent/` on the volume.

## 10. What a device stores

Encrypted with the device key-store key (AES-GCM, via the `cryptography` package): saved
screens (each opened screen's last version, the 200 most recent), the outbox, opened
attachments up to 500 MB on the phone and 2 GB on the desktop, the device TLS key, the
pinned server fingerprint, and settings. Nothing else.

The fingerprint or PIN check after a pause (`local_auth`) guards the app's screens only;
the key-store key itself is not bound to it. Whether `flutter_secure_storage` can require
user authentication for the key is to verify.

Dart packages (pub.dev, 2026-12-17): `flutter_secure_storage` 11.2.0 (key store; BSD-3;
Android and Linux), `sqlite3` 3.9.3 (saved screens and outbox; MIT), `cryptography` 2.9.0
(AES-GCM), `local_auth` 3.0.4, `flutter_foreground_task` 11.0.3 (background connection),
`uuid` 4.7.0 (UUIDv7 action ids). Each still needs its licence and Linux support checked
before it is added.

## 11. Tests

One check per rule, each runnable without a phone:

| Rule | Test |
|---|---|
| 1 | Run AIO with a fixture mailbox, a fixture Signal chat and an upload, unlock, then restart the host VM. Search the host's disk outside `volume.img` (container storage included), the journal and the unlock service's logs for strings from the mailbox, the chat, the upload, keychain values and the passphrase, and check that the VM has no swap: none found. Once before release, run the real containers with throwaway Proton and Signal accounts and diff `/var/lib/containers`, `/var/tmp` and `/tmp` before and after. |
| 2 | An agent fixture prepares `mail.send`. Sending `confirm` over a process socket, after 15 minutes (with `AIO_CLOCK_OFFSET`), or not at all: nothing reaches the fake SMTP server. Sending it within 15 minutes from a paired device: exactly one mail, also when `confirm` is sent twice. A `describe` layout that leaves out Bcc, one that leaves out an empty Bcc, and one with the root pointer: the prepare is refused; the card's values equal the stored params. |
| 3 | Agent screens and stream parts with an `on` handler naming a `change` action, an unknown action, a `read` action, a `Confirm card`, an input, a text with an https URL and a text with markdown image syntax: all but the `read` one are rejected. |
| 4 | A process asks `secret.get` for another process's entry, sends `register` under another name, hands `file.put` a symlink to `keychain.json` or a path outside its spool, and asks `file.get` for a file of another request; a process other than `conn-signal` opens signal-cli's socket: all refused. |
| 5 | Send one action id twice at once from two clients: one SMTP delivery. Confirm a prepared action and kill the runner right after the confirm transaction: one delivery after the restart. Send one with the connector's `AIO_FAULT=after_send`, restart it and repeat the id: one delivery, answered `unknown`. Send one with the runner's `AIO_FAULT=before_forward` and restart the runner: one delivery after the restart. |
| 6 | Connect to 8443 and 7443 with an unpaired, a waiting and a removed certificate, and resume an earlier session of a removed device: all fail. Port 7444 is closed without a valid code, and with one answers only `/v1/pair`. A device removed while connected loses its connection within 1 s. A client pointed at a server with another fingerprint refuses it. |
| 7 | Kill a connector in a loop, and make another hang, while an app is used: its other requests are answered within 1 s. |
| 8 | Rename a new manifest folder into place while clients are connected: it appears in `apps`, and its screens open with no client update and no runner restart, with its glyph; a glyph name not in the set draws the plain tile. |
| 9 | A client with catalog 1 opens a screen using a catalog 2 component: it gets a `Notice` instead, and full screens on later changes. |

Also: conformance fixtures (screen documents, patches and an unknown enum value, shared by
the Rust and Dart test suites); an injection test with a scripted fake model that tries to
send, forward and confirm by every tool it has, asserting that nothing changes without a
`confirm` from a paired device; the unlock sequence end to end in a VM; recorded fixtures
for whatsmeow and Bridge; and on the phone: a background connection held for 24 hours, and
open-screen time under 100 ms for a saved screen. Limits: pairing codes expire, die after 5
wrong tries, and a waiting device gets nothing; the unlock delay survives a restart; `ask`
is refused past the cap, without a cap and for a paid model without prices; over-long
lines and messages, over-large uploads, slow readers and connections past the count limit
are cut off as stated; the unlock ports drop slow headers and idle connections. Unlock:
a stale `run/ready` is deleted before the units start; a process that never registers
gives the 120 s warning; a restart of the unlock service while unlocked, and a kill of it
between mount and `systemctl start`, end `unlocked` with all units running; failed attempts are listed while locked and shown once per device after
unlock.

## 12. Build order

Planned with the user on 2026-12-17; `DESIGN.md`, "Build order", holds the reasons.

0. Component library: the catalog's typed structs in `aio-protocol`, the generated Dart
   types, then all 72 component sets in the gallery with screenshot tests, each reviewed by
   the user (done 2026-12-18).
1. Thin slice on the desktop client over mutual TLS with one dev-paired certificate: the
   runner, `aio-app` and the Mail app on a fake IMAP server with a fixture mailbox; inbox,
   thread, mark as read or unread.
2. Real mail on the secure base: unlock service, encrypted volume, pairing, the Proton
   connector through Bridge, sending and the outbox.
3. Phone: mail on Android with the background connection, notifications and NetBird, on
   GrapheneOS without Play services.
4. Search and the agent, over mail.
5. Signal.
6. Calendar and Contacts on Radicale, with the move out of Proton.
7. WhatsApp.

## Known limit

A copy of the host disk holds `server.key` and the NetBird identity, so a clone run while
the real server is off could pose as the server and catch the passphrase typed on the
locked screen. The user accepted this on 2026-12-17 (`DESIGN.md`, Deployment and unlock).

## Still open after this draft

- Work access (deferred with work).
