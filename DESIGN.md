# AIO design

Stage: brainstorming finished into decisions; nothing is built or designed in detail until
The user says so. This file is the consolidated state on 2026-12-14. Numbers in brackets are
the decisions in `DESIGN-notes-2026-12-14.md`, which keeps the history, the questions as
asked, the critic's findings and the research summaries. Scraper reports with quotes are
in `research/`.

Choices that Claude settled for data safety after the critic's findings, and Claude's
readings of decisions, were marked "(default)" and "(reading)"; the user confirmed all of them
on 2026-12-17, and each now says so where it stands. A second critic checked this file
against the notes on 2026-12-14; its corrections are applied here; the user accepted them on 2026-12-17.

## Goal, given by the user

- A personal all-in-one application that uses different apps headless.
- A server: one centralized machine where everything runs (the headless runner).
- Clients for GrapheneOS and Linux.
- The headless runner orchestrates the UI in the client.
- Each embedded app or functionality is its own crate.
- The client UI is consistent.
- The user can navigate the UI and ask an agent anything.
- New apps and features can be added at any time.
- The headless runner has its own keychain for authenticating each app and service.
- The architecture matters most, because of the project's potential size.

One user (the user), one home server, a GrapheneOS phone and a NixOS desktop.

## Shape

```
phone / desktop (Flutter, Dart)
        |  JSON over NetBird, paired devices only
unlock service (tiny, on the server host)      opens the encrypted volume, starts containers
        |
AIO container:  runner -- apps (Mail, Calendar, Contacts, Chat) -- connectors -- agent
        |          every message between client, apps and connectors passes through the
        |          runner; the agent also calls the model provider on the internet
containers beside it:  Proton Bridge, signal-cli, Radicale
```

## Server

Backend language: Rust for the runner, the keychain and the shared contract, and the
default for new apps and connectors [16]. The WhatsApp connector is the one exception, in
Go [26]. The contract between runner and apps is defined first; it carries the
architecture [1].

### Deployment and unlock

- AIO's own programs (runner, apps, connectors, agent) run in one podman container; the
  runner starts and supervises them [32, 6, 24].
- Proton Bridge, signal-cli and Radicale each run in their own container beside it, kept
  running by podman; connectors reach them over their normal protocols. Each is updated
  alone and cannot see AIO's files [32].
- Restarts (proposed by Claude 2026-12-17, not yet seen by the user): each container is a
  podman Quadlet unit with `Restart=on-failure` and no install target, so systemd restarts a
  crashed outside program but nothing starts at boot; the unlock service starts the units
  after it opens the volume.
- Proton Bridge's own keys (proposed by Claude 2026-12-17, not yet seen by the user): Bridge
  v3.27.2 on Linux keeps its secrets in `pass` when that is installed, else in a Secret
  Service (`pkg/keychain/helper_linux.go`). In its container it uses `pass`, with the GPG
  key and the password store on the encrypted volume.
- Everything AIO and the outside programs store lives on one encrypted volume: keychain,
  app copies, chat history, WhatsApp and Signal keys, Bridge and Radicale data, agent
  conversations, logs [35, 33].
- After a restart only a small unlock service runs. It tells a client that AIO is locked,
  accepts the passphrase from a paired client, opens the volume and starts all containers.
  The runner has no control over the server [35, 9].
- The passphrase travels from client to server, so that channel is authenticated and
  encrypted on its own [9].
- Any paired device may send the passphrase, so the user unlocks from whichever device is at
  hand; all of them show "AIO is locked" until then. Phone and desktop show the same live
  data, and a change on one shows on the other (the user, 2026-12-17).
- Wrong passphrase (the user, 2026-12-17): each wrong attempt doubles the wait before the next,
  from 1 second up to 15 minutes, and every paired device is told about the failed attempt.
  The user can never be locked out.
- Outside the volume, readable before unlock: the unlock service itself, its settings and
  the list of paired devices it needs to recognise a client [35]. The server's TLS key is a fourth
  item there: the unlock service needs it before unlock (the user, 2026-12-17, accepting the
  spec critic's finding); it is readable by root only. What else on the host
  may hold traces (system logs, swap, container layers) is open.
- Until the user unlocks, nothing fetches, stores or notifies [9, 35].
- Threat covered (confirmed by the user 2026-12-17): a stolen disk, a backup,
  or a copy of the stopped machine. Not covered: a snapshot of the running machine with
  its memory, a compromised Proxmox host [35].
- Known limit (the user, 2026-12-17, spec critic finding): a copy of the host disk holds the
  server's TLS key and NetBird identity, so a clone run while the real server is off could
  pose as the server and catch the passphrase typed on the locked screen. Accepted and
  stated: the clone has no fresh data, so the user would notice, and the recovery key plus a
  new passphrase closes it. A password-authenticated exchange would not help, since the
  clone also holds the volume.
- The volume is a LUKS2 image file, cryptsetup 2.8.9 (2026-11-23) (the user, 2026-12-17):
  without the passphrase no file names, sizes or count are visible. The unlock service runs
  as root on the host to open and mount it.
- Lost passphrase (the user, 2026-12-17): at setup the volume gets a second LUKS2 key slot
  with a long random recovery key that the user keeps offline (paper or a password manager).
  Either key opens the volume; the passphrase can then be reset.
- Backups copy the volume in its encrypted form [35]: the VM's normal Proxmox backup
  (vzdump in snapshot mode) carries the image along (the user, 2026-12-17). Nothing extra is
  built; a restore brings back the whole VM. The copy is only as consistent as a crash, so
  every store on the volume must survive a sudden stop (for example SQLite in WAL mode).

### Runner

- Starts each app and each connector as its own process, talks to it over a local socket,
  restarts one alone when it crashes, and adds an app without restarting itself. A shared
  library crate carries the versioned protocol for app authors [6, 24].
- Every app and connector has exactly one connection, to the runner. The runner passes
  requests between an app and its connectors, and is the one place for access rules,
  logging and the confirm step [30].
- Describes screens to clients; clients send input back [4, 14].
- Hands each process only its own secrets from the keychain [6, 24, 9].
- Stays small: it is the single point of failure [30].

### Apps and connectors

- The user sees apps by kind: Mail, Calendar, Contacts, Chat. A service is an account inside
  the app of its kind [8].
- An app crate owns the surface of its kind (data, actions) and its screens. It declares
  each action once; UI and agent both use that declaration [8, 7].
- A connector crate only fetches and sends for one service, behind the connector contract
  of its kind. It may be an adapter to a service, may talk to an outside headless program,
  or may be written from scratch; app and runner cannot tell which [1, 8].
- A connector may be written in another language than Rust; it only has to speak the
  protocol [24].
- A connector can report "needs the user" (QR code to link, 2FA code, re-login); the app
  shows that step with normal components, and a notification and a badge on the app point
  to it, so linking an account never leaves AIO (critic finding 8, confirmed by the user
  2026-12-17).
- An app crate without connectors is a stand-alone app; a service of a new kind needs its
  app crate first [8].
- Every app kind supports several accounts side by side [2].
- Radicale is reached only through AIO (the user, 2026-12-17): the phone's own calendar and
  contacts apps do not sync with it, AIO's notifications cover reminders, and the dialer and
  other apps do not know AIO's contacts.

First connectors:

| Kind | Service | Path |
|---|---|---|
| Mail | Proton | Proton Bridge on the server (local IMAP/SMTP), Rust connector [2] |
| Calendar, Contacts | Radicale 3.9.3 on the server | CalDAV/CardDAV, Rust connector. Proton offers no supported way in, so the entries leave Proton and are moved once. Corrected 2026-12-17: Radicale does have a web interface; its docs say "You can use Radicale's web interface (e.g. <http://localhost:5232>) to create and manage address books and calendars" [19, 23] |
| Chat | Signal | signal-cli 0.14.11 (Java) as linked device, Rust connector talking to it [12, 25] |
| Chat | WhatsApp | whatsmeow as linked device, connector written in Go; the user accepts the suspension risk, which may not be reversible [12, 17, 26] |

Work (Google Workspace mail, calendar, contacts; Slack) is deferred. The design keeps
OAuth logins and several accounts per app so work is added later like any connector; it
then needs the employer's admin (an internal app for Google and for Slack) [3, 5]. Media
is not in the first set [2].

### Inside an app (designed with the user from 2026-12-17, before the build order)

- Every app sits on one shared crate, `aio-app` (the user, 2026-12-17: "Shared aio-app
  crate"). It does the socket, `register`, routing requests to the app's handlers, and
  keeping track of which screens are open and sending them again. An app writes only its
  data, its action handlers and one function per screen. The crate stays small and is
  versioned with the protocol.
- Screens between runner and app (Claude's choice, put to the user with the next question
  and not objected to): the runner asks `screen.open {route, params}` when a client opens a
  screen and the app answers the whole document; `screen.close` when no client has it open
  any more; the app sends `screen.update` with the whole new document.
- After each saved change to its data, `aio-app` runs every open screen's function again
  and sends each result; the runner's diff drops those that did not change (the user,
  2026-12-17: "All open, after each change"). Only a few screens are open at once and each
  reads a window of rows, so this stays cheap. Text the user is typing survives: it lives in
  the client's state under `$bindState`, and the app's copy of that path does not change,
  so the diff never touches it.
- An app writes a screen with typed components: one Rust struct per catalog component,
  props typed, in `aio-protocol` (the user, 2026-12-17: "Typed components"). schemars puts
  them into `protocol.schema.json`, so the client's Dart types come from the same source
  through quicktype; a wrong or missing prop fails at compile time on both sides. A new
  component means a catalog bump.
- Database: SQLite, one file per app, through rusqlite 0.44.0 (crates.io 2026-12-10)
  (the user, 2026-12-17: "SQLite, one file per app", after asking whether a bigger database
  would be more robust; PostgreSQL 19.0 was weighed and set aside: an extra container,
  upgrades at each major version, more memory, and roles instead of file permissions for
  [35]). Each app lists numbered SQL migrations; `aio-app` applies those above `PRAGMA
  user_version` in one transaction on start. Migrations only go forward; an app that finds
  a newer schema than it knows refuses to start and the runner shows why.
- Taking in data: a connector's event carries no content; it only tells the app to sync.
  The app always pulls with `sync {cursor}` and saves the changes and the new cursor in
  one transaction (the user, 2026-12-17: "Events only nudge"). A lost event or a crash costs
  nothing, since the next sync catches up, and data enters by one path only.
- Layout: one repo, one Cargo workspace, folders by feature: `protocol/`, `app-kit/`
  (`aio-app`), `runner/`, `unlock/`, `apps/<kind>/`, `connectors/<service>/`, `agent/`,
  `search/`, `client/` (Flutter) and `connectors/whatsapp/` (a Go module) (the user,
  2026-12-17: "One repo, one Cargo workspace"). A protocol change lands in one commit
  across runner, apps and client.
- Tests: `aio-app` has a test kit that runs an app in-process against a fake runner and a
  temporary SQLite file (see handlers below), with scripted connectors answering from fixtures; a test opens a
  screen, sends an action or an event and checks the result, and screen documents are
  compared as snapshots with insta 1.49.0 (crates.io 2026-10-03, dev-dependency only)
  (the user, 2026-12-17: "Test kit in aio-app"). SPEC.md's end-to-end tests of the rules stay
  as they are.
- Handlers run concurrently on tokio, so a slow `mail.send` never holds up a screen; writes
  go through one SQLite connection, one transaction at a time, and the screens are drawn
  again after each commit; screen functions read through their own connections, which WAL
  allows beside the one writer (the user, 2026-12-17: "Concurrent, one writer"). A handler
  calls its connector first and writes afterwards, never holding a write transaction across
  a wait. Since an in-memory SQLite database belongs to one connection and has no WAL, the
  test kit opens a temporary database file instead (Claude's spec choice, following from
  this).

### Data

- Each app keeps its own copy of its content on the server (mail, chats, calendar,
  contacts), so screens load from the copy [31].
- Search across apps (the user, 2026-12-17): one central index, tantivy 0.27.0 (crates.io
  2026-10-17), for the user's searches and the agent's. Apps feed it through the runner and
  keep it up to date. It runs as its own search process, not in the runner, which stays
  small [30] (placement by Claude). That process holds a copy of all content.
- History (the user, 2026-12-17): everything kept. AIO copies all the service offers and keeps
  every chat message it receives from then on, even when the phone apps delete old ones;
  search and the agent see all of it and the volume grows with it. Signal and WhatsApp
  linked devices receive little or no history from before linking.
- Protection comes from the encrypted volume, so any database can be used [35].
- While unlocked, separation between apps rests on file access rules [35].

### Keychain

- The runner's keychain holds the secrets of every app and service, including the model
  key; it lives on the encrypted volume [9, 20, 35].
- One passphrase, entered by the user from a client after every restart [9].
- Format (the user, 2026-12-17): a plain JSON file on the volume, readable only by the
  runner's user; no second encryption. Each app and connector runs as its own user in the
  container, so none can open it; the runner hands each process its own secrets.
- The passphrase prompt is drawn only by the client app itself, never from a screen
  description (confirmed by the user 2026-12-17) [34].

### Agent

- Sits next to the normal screens; can search and read across all apps [7].
- Uses a hosted model through an API behind one setting, so the provider can be changed.
  What the agent reads for a question leaves the home server for that provider; each use
  costs money and needs internet [20].
- Is an own loop in Rust that calls the provider's web API directly; one small adapter per
  provider; it is the only process holding the model key [28].
- First providers (the user, 2026-12-17): "Anthropic + any OpenAI compatible api including
  ollama". So two adapters: the Anthropic API, and the OpenAI-compatible
  `/v1/chat/completions` with tools, which also reaches Ollama (its docs list
  `/v1/chat/completions` with tools, `http://localhost:11434/v1/`), Mistral, OpenRouter and
  others by base URL. With a local Ollama what the agent reads stays at home; it then needs
  no key and costs nothing per use.
- Spending (the user, 2026-12-17): a monthly cap in AIO. The agent adds up the token usage each
  answer reports, prices it per model, and refuses new questions once the user's monthly amount
  is reached; the agent panel shows what is spent. Each question also has a step limit, so
  one loop cannot run away. Local Ollama counts as free.
- Its screens display only: information, and links that open a normal AIO screen. They
  never contain an action that changes anything; the runner rejects an agent-written
  screen that references one [34].
- A change is prepared only when the user's own prompt asks for it. The runner then draws its
  own confirm card from the stored prepared action, with the real recipient and content,
  and nothing runs until the user confirms [7, 34]. On a normal screen, the user's own tap on
  an action (Send) is the act itself and needs no card.
- How that is enforced (the user, 2026-12-17, second critic of the spec): the agent model
  judges from the prompt whether a change was asked for; the runner links each prepared
  change to the user's latest message itself, and the confirm card is the real lock. No
  "may change things" toggle.
- Content read from mail or chat is data, never orders [7].
- Agent requests are not queued offline [10].

### Messages

- All three links (client to runner, runner to app, app to connector) carry JSON, with
  one shared definition as JSON Schema for the Rust, Dart and Go types [29, 27]. The source
  is the protocol crate's serde types (the user, 2026-12-17): schemars 1.2.3 (MIT, crates.io
  2026-10-12) writes the JSON Schema from them, the schema is committed so each change shows
  in the diff, and quicktype 26.0.0 (Apache-2.0, npm 2026-07-20; reads JSON Schema, writes
  Dart and Go) generates the Dart and Go types at build time. quicktype runs on Node, a
  build-time tool only.
- Runner-to-app and app-to-connector share one envelope [30].
- Each app and connector talks to the runner over its Unix socket with newline-delimited
  JSON: one message per line of compact JSON, readable in logs and testable by hand with
  socat (the user, 2026-12-17). Go's reader needs a higher line limit for large messages.
- Screen changes: an app always sends the whole new screen; the runner works out the patch
  for the clients by comparing it with the last version (the user, 2026-12-17: "Runner
  compares"). Apps never write patches.
- Every action carries an id made by the client; runner and connector apply an id once
  (critic finding 6, confirmed by the user 2026-12-17).
- The client tells the runner its component catalog version; the runner sends only what
  that client can draw (critic finding 10, confirmed by the user 2026-12-17).

## Client

- One Flutter app for GrapheneOS and Linux, written entirely in Dart: renderer,
  connection, saved screens, outbox, on-device encryption [13, 27].
- A screen is one JSON document in json-render style: elements (type, properties,
  children), a state object the elements bind to, and named actions, each marked as
  reading/navigating or changing. Apps produce it with typed code; the agent writes the
  same JSON, limited as above; that costs more tokens than a compact text form, which is
  accepted [14, 34].
- The components are a closed, versioned catalog of general components; a new component
  needs a client update on both platforms, a new app built from existing components does
  not [4, 14].
- Look: a completely custom component library on Flutter's base widgets, no Material, no
  community kit. It is designed by the user and Claude together in figcraft, for phone and
  desktop sizes, before any Flutter component is built [15, 22]. AIO builds each
  component's keyboard, focus and screen-reader behaviour itself. About 20 components are
  needed before the first apps are usable; comparable libraries measure 9 to 15 thousand
  lines for 50. A component gallery and screenshot tests come before the apps, and the user
  reviews each component on phone and desktop [15].
- Instant: saved screens are shown at once and refreshed when the runner answers;
  navigation between saved screens, typing, scrolling and paging need no round trip; an
  action shows its result at once and is corrected if the runner refuses it [10]
  (critic finding 5, confirmed by the user 2026-12-17).
- Offline: saved screens stay readable, marked as not current. Actions that their app
  declares as queueable wait in an outbox and run when the connection returns; each has
  waiting and failed states; the runner decides what happens when a queued action clashes
  with a change made meanwhile [10]. A queued action never expires: after 24 hours its card
  says how old it is, and before sending anything older than 24 hours the client asks the user
  once ("Send 3 waiting items from yesterday?"), so nothing stale goes out unseen and nothing
  is dropped silently (the user, 2026-12-17). Queued actions wait on the client while AIO is locked
  (critic finding 6, confirmed by the user 2026-12-17).
- Notifications: the client keeps its own connection to the runner in the background and
  shows notifications from it; no Google push, no separate push server. Android shows a
  permanent notice that AIO is running; battery use and reconnecting are AIO's job [21].
- Transport (the user, 2026-12-17): one WebSocket over TLS between client and server, with a
  certificate per device made at pairing (mutual TLS; rustls 0.23.49 on the server, Dart's
  `WebSocket.connect` with a `customClient` whose SecurityContext holds the device
  certificate). Runner and unlock service both check it, so a device that is not paired is
  refused at connect and removing a device revokes its certificate; this also gives the
  passphrase its own encrypted, authenticated channel [9]. Consequence: Dart's
  SecurityContext takes the private key as bytes, so the device's TLS key cannot stay
  inside the hardware key store; it is stored encrypted with the key-store key and held in
  memory while AIO runs.
- Pairing (the user, 2026-12-17): the first device pairs with a one-time code that the unlock
  service prints on the server console at first setup. Each later device scans a
  short-lived QR code shown by an already paired device, and the user confirms it on that
  device. Any paired device can remove another [36].
- Reachability: the runner listens only on the NetBird network [11]; so does the unlock
  service (follows from 35, confirmed by the user 2026-12-17). Each device is paired once; a device that only
  joined the network gets nothing [11].
- Remote content (the user, 2026-12-17, critic of the spec): mail shows no remote images
  until the user taps "Load images" on that mail; agent screens never load remote images or
  show external URLs, and their links only open AIO screens.
- New app icons (the user, 2026-12-17: "Pre build a large set of icons"): a large set of
  two-tone glyphs is drawn up front and ships with the client; a new app names one from
  the set, so it keeps the designed look with no client update (Rule 8).
  The set holds about 60 glyphs, named by the kind of app like the first 12 (the user,
  2026-12-17: "About 60", "By app kind"). The user approved the list of 48 new kinds and then
  all 48 drawings on 2026-12-17, in four batches (Wiki and Translate redrawn once): Weather, Maps, Travel, Car, Packages, Health, Fitness, Sleep, Medication, Nutrition, Meditation, Recipes, Shopping, Inventory, Garden, Pets, Family, House, Energy, Security, Podcasts, Video, Radio, Games, Camera, Recorder, Journal, Habits, Bookmarks, Wiki, Documents, Projects, Timesheet, Learning, Translate, Invoices, Events, Social, Phone, Passwords, Settings, Backups, Servers, Network, Downloads, Code, Terminal, Stats.
  They are drawn in app_icons_twotone.py (NEW_PARTS) and join the App glyph set in the
  design file when the client is built.
- Device data: saved screens and the outbox are encrypted with a key in the device's
  secure key store (desktop: the system's secret store); AIO asks for fingerprint or the
  device PIN after a pause. Files and attachments (the user, 2026-12-17) travel as files over the same
  mutual-TLS server, fetched by id with plain HTTPS, never inside the JSON messages. An
  attachment the user opens is saved on the device, encrypted like the saved screens, and the
  oldest are dropped past a size cap (for example 500 MB on the phone). Any paired device can remove another, which stops new data
  reaching it but does not erase what it already saved. Someone who can unlock the phone
  can open AIO [36].

## Visual design (in figcraft, started 2026-12-14)

File: `aio.figcraft` (pages Foundations, Components, Screens); edited under
`~/figcraft/aio/` and copied here. Public repo: github.com/SchotjeChrisman/aio,
which tracked only that file until 2026-12-18, when the user chose to publish the code there
too ("The public repo").

- Dark and light from the start: every colour is a named role with a dark and a light
  value, and components use the roles (design question 1).
- Sketch round 1 (2026-12-14, board "Style sketches 1"): one inbox in four styles (Quiet,
  Soft, Editorial, Console). The user did not pick a style: "These design are based on the
  apps we currently designed for but those are just the start so this layout does not
  work." The shell must hold any number of apps; a fixed bar of four apps is rejected.
  Layout comes before style.
- Sketch round 2 (board "Layout sketches 2"): four shells for an open-ended set of apps
  (home and launcher, dock with pins, command bar, one stream). The user chose 1, home and
  launcher, and asked for different layouts of it (design question 3).
- Sketch round 3 (board "Home sketches 3"): four home layouts (ask first, widgets, index,
  today plus drawer). The user's direction for mobile, in their words:
  - "I like the widgets but not every apps should add a widget, widgets need to be
    configured deliberately."
  - "After widgets I would like a grid of two rows with 4 apps based on behaviour and an
    algorithm."
  - "I want the search/chat at the bottom."
  - "I like the bottom drawer for the complete list of apps."
  - "I do like the greeting."
  Desktop: "Not sure yet, might need some variations based on mobile".
- Sketch round 4 (board "Shell sketches 4"): the mobile shell as described plus three
  desktop variations (centred, sidebar, agent panel). Mobile shell settled (design
  question 5): greeting; widgets the user chooses, only from apps that offer one;
  two rows of four apps suggested from use; the ask field inside a bottom drawer that
  pulls up to show all apps; inside an app a home button left of the ask field. The
  drawer lists all apps as one flat alphabetical grid, not in groups.
- Desktop shell settled (design question 6): the agent panel variation. Suggested apps
  sit in a narrow rail on the left, the app or home fills the middle, and the agent's
  conversation is a standing panel on the right with the ask field at its bottom.
- Sketch round 5 (board "Style sketches 5"): four design languages on the settled shell
  (quiet, soft, editorial, console). The user (design question 7): "I like A the most but
  its not it yet, iterate on it". A is Quiet: thin outlines, small radii, one calm blue,
  Inter.
- Sketch round 6 (board "Quiet sketches 6"): four iterations of Quiet (layered, colour per
  app, typographic, sharp). The user (design question 8): "definetly not A3, the others are
  too alike". A3 was the typographic one: Montserrat headline and figures, hairline rules
  instead of boxes, neutral greys with a warm accent. The next iterations must differ
  more from each other.
- Sketch round 7 (board "Quiet sketches 7"): colour blocks, tonal blue, monochrome,
  raised. The user (design question 9): "Still not it, do more different styles. Also use
  better icons for the apps".
- Sketch round 8 (board "Style sketches 8"): glass, vivid, paper, bold, relief, with drawn
  line icons for the apps instead of letters (Claude's own paths in `app_icons.py`, not an
  icon set; which icon set AIO uses is open).
  The user chose E Glass (design question 10): the page is a soft gradient; cards, fields and
  panels are translucent sheets over it with light edges; Inter; drawn line icons.
- Sketch round 9 (board "Glass sketches 9"): Glass on every settled screen, dark and
  light: mobile home, drawer open with all apps as a flat alphabetical grid, inside an
  app, edit widgets; desktop home and inside an app. The user: "less colorfull".
- Sketch round 10 (board "Glass sketches 10"): Glass in four steps of less colour (muted,
  slate, graphite with one accent, graphite). The user (design question 12): "E4 Graphite,
  lets add color intentionally to this. Also I prefer light mode over darkmode, both must
  be made but I feel like you prioritize dark mode".
- Settled from that: the base is Graphite glass, neutral grey without hue. Colour is added
  only where it has a stated job. Light mode is the primary theme and is designed and
  shown first; dark mode is still made for everything.
- Sketch round 11 (board "Colour sketches 11"): four jobs colour could have on Graphite
  glass (state, action, apps, the agent), light theme first. The user (design question 13):
  "C1 (but not for every number like in the widgets) + C4".
- Settled from that: colour has two jobs. State: blue for new or unread, amber for due,
  as small markers and never on the figures in widgets. The agent: a gradient ring and
  orb on every ask field, and nothing else may use a gradient.
- Sketch round 12 (board "Graphite sketches 12"): the whole shell in Graphite glass with
  those two colour jobs, light first: state as a dot before unread list items and as a
  badge on the corner of an app's icon. The user (design question 14): "Change the agent
  colors, app icons, icons, font and still a couple layout stuff. The overall language is
  set now more details. Also I like less radii".
- Settled from that: the overall design language is Graphite glass as in round 12. Still
  to work out, one at a time: smaller corner radii, the font, the agent's colours, the
  icons in the interface, the app icons, and layout points the user has yet to name.
- Sketch round 13 (board "Type sketches 13"): corner radii cut by about half (cards 20 to
  10, fields 16 to 8, drawer 28 to 14, app tiles 15 to 10) and four fonts on the same
  screens: Inter, IBM Plex Sans, Manrope, Source Sans 3. The last three are OFL fonts
  fetched from github.com/google/fonts into `~/figcraft/aio/fonts/` for
  sketching only; figcraft must load them again in every session.
- Font settled (design question 15): Manrope (OFL, variable weight, bundled in the app).
  The smaller radii of round 13 drew no objection and stand until the user says otherwise.
- Sketch round 14 (board "Agent sketches 14"): four colourings for the agent's ring and
  orb, all clear of the state colours blue and amber: violet to pink, teal to green, one
  flat violet, prism. The user (design question 16): "Span more of the color spectrum but
  not as much as prism".
- Sketch round 15 (board "Agent sketches 15"): four three-colour gradients between the
  two-colour ones and prism: dusk, sunset, aurora, lagoon. The user (design question 17):
  "Yellow (gold) -> Red (maroon) -> Blue (Navy)".
- Agent gradient settled in hue and order: gold, then maroon, then navy. Exact shades are
  open (round 16). Noted for the user: gold sits next to the amber that means due and navy
  next to the blue that means new; they differ in shape (ring against dot), not in hue.
- Sketch round 16 (board "Agent sketches 16"): that gradient in three sets of shades, deep,
  bright and soft. The user (design question 18): "Dark: Soft, Light: brighter and more
  saturated". Dark theme: soft (#E3C567, #A8475F, #4460B0). Light theme: brighter and more
  saturated than the bright set shown (#F5C518, #B3123B, #1D3FA8); round 17 shows two steps.
- Agent colours settled (design question 19, "L1, remove the gradient dot in the input, it
  makes it look weird"): the ask field carries a gradient ring only, no dot inside. Light
  theme #FFC61A, #C8102E, #1E44C8; dark theme #E3C567, #A8475F, #4460B0.
- Sketch round 18 (board "icon-sets-18"): a specimen of four icon sets, interface icons
  plus the twelve example apps in every style each set has, light and dark. Read from
  Iconify's npm packages on 2026-12-15: Lucide (@iconify-json/lucide 1.2.166, ISC, line
  only), Phosphor (@iconify-json/ph 1.2.2, MIT, six weights incl. duotone and fill),
  Tabler (@iconify-json/tabler 1.2.51, MIT, outline plus filled for part of the icons),
  Solar (@iconify-json/solar 1.2.18, CC BY 4.0, credit required). The packages were
  unpacked in the session scratchpad only; the composed sheet is
  `~/figcraft/aio/icons/icon-sets-18.svg`. The user (design question 20): "None
  of these are exactly right. I want detailed icons like solar dual tone but less rounded
  and less stray lines for example in the calendar".
- Sketch round 19 (board "icon-twotone-19"): the twelve apps in the two-tone style of
  seven sets, read from Iconify's npm packages on 2026-12-15: Solar bold duotone as the
  reference, Phosphor duotone (MIT), IconPark two-tone (@iconify-json/icon-park-twotone
  1.2.4, Apache 2.0), Lets Icons duotone (lets-icons 1.2.2, CC BY 4.0), Ant Design
  two-tone (ant-design 1.2.9, MIT), Stash duotone (stash 1.2.4, MIT), Iconamoon duotone
  (iconamoon 1.2.2, CC BY 4.0). Sheet: `~/figcraft/aio/icons/icon-twotone-19.svg`.
  The user (design question 21): "D4 is closest but not yet it, some are too light and I
  don't like the lines for calendar, notes and music".
- Sketch round 20 (board "icon-lets-20"): Lets Icons with its second tone at 25 (the
  set's own), 45 and 60 percent, its solid one-tone style, and four other drawings each
  for Calendar, Notes and Music. Lets Icons is CC BY 4.0: the app must name the author
  (Leonid Tsvetkov). The user (design question 22): "It is not about the second tone, it
  is about the wrong tone in the wrong place".
- Sketch round 21 (board "icon-own-21"): AIO's own twelve app icons
  (`~/figcraft/aio/app_icons_twotone.py`), drawn to one rule: a solid part
  and a second-tone part (40 percent) that are both large enough to read, no thin lines,
  corners of 2 on a 24 grid. Shown at tile size, enlarged, and beside the Lets Icons
  row. Own drawings carry no licence duty.
- App icons settled (design question 23, "Yes, O1 is the direction"): AIO draws its own
  two-tone app icons to the round 21 rule; every app added later gets one drawn the same
  way. Single icons may still be redrawn.
- Sketch round 22 (board "icon-interface-22"): four candidates for the interface icons
  (home, add, search, settings, edit, delete, notify, send, close, more, back, done)
  under the settled app icons: Lucide (ISC; Flutter package lucide_icons_flutter 4.0.5,
  published 2026-11-27), and Phosphor bold, duotone and fill (MIT; phosphor_flutter
  2.1.0, published 2024-05-10).
- Interface icons settled (design question 24, "I1 Lucide"): Lucide line icons for
  actions and navigation; AIO's own two-tone drawings for apps.
- Sketch round 23 (board "Current sketches 23", generator `sketches_current.py`): all
  six screens, light then dark, with everything settled so far: Graphite glass, the
  smaller radii, Manrope, state dots and badges, the agent ring without its dot in the
  per-theme gold, maroon and navy, AIO's own app icons and Lucide for home and add.
  Shown to the user as the base for the layout points they still wanted to change.
  Asked which layout points (design question 25), the user: "share the latest design in the
  airdrop share so I can comment on it on my device". Handed over on 2026-12-15 in the
  airdrop folder `2026-12-15-aio-design` (the design file and the round 23 image).
- The user's comments on round 23, made in figcraft on 2026-12-15 (their commented copy is
  kept at `~/figcraft/aio-commented-2026-12-15/aio.figcraft`; the working file
  does not carry the comments, because they hold the user's name and that file is public):
  1. Mobile home, on the ask field: "Move the agent input outside the drawer"
  2. Mobile home, on the drawer's grip: "The drawer handle has too light of contrast"
  3. Mobile home, on the first row of widgets: "Widgets are not aligned"
  4. Inside an app, on a mail row: "Add avatars in the inbox"
  5. Inside an app, on the home button beside the ask field: "Remove the home button
     from this place"
  6. Edit widgets, on the "Available" list: "Apps can have multiple widgets, make each
     one a separate option"
  7. Desktop home, on the plus at the foot of the rail: "What is this plus button?"
  8. Desktop inside an app, on the opened mail: "Improve the mail rendering"
  9. Drawer open, on an app tile: "Apps in the drawer need to be a list"
- Sketch round 24 (board "Comment sketches 24", generator `sketches_comments.py`): the
  nine comments worked in. 1: the ask field is a bar of its own at the foot of the
  screen, the drawer slides up from behind it and at rest shows only its handle above
  the field. 2: the handle in the muted text colour. 3: every widget the same height.
  4: round avatars with initials in mail rows. 5: home button in the title bar, with a
  second row showing the other way (no button; Home is the drawer list's first row and
  the back gesture leads home). 6: one row per widget, named, with its app beneath.
  7: the plus was Claude's leftover from round 4 for "add an app" and never decided;
  drawn instead is an all-apps button, since the desktop has no drawer. 8: the opened
  mail has subject with archive and delete, sender with avatar and address, a rule,
  text at 150 percent line height, reply and forward at the foot. 9: the drawer's apps
  as an alphabetical list of rows.
- Desktop sidebar settled (design question 26, on comment 7): "Sidebar should display all
  apps, it is the app drawer". The rail no longer shows only the suggested apps and
  needs neither a plus nor an all-apps button. This replaces the earlier "narrow rail of
  suggested apps"; the suggested apps stay on the home screen.
- Going home settled (design question 27, on comment 5): "Breadcrumbs + back/forward
  buttons + start button in the header". Every screen gets a header with a start (home)
  button, back and forward, and breadcrumbs.
- Sketch round 25 (board "Header sketches 25", generator `sketches_header.py`): the
  header (start button, back, forward, breadcrumbs with the last crumb as the screen's
  title, a note or action at the end) on every phone and desktop screen, home included;
  the large app title is gone. The desktop sidebar lists all twelve apps alphabetically
  with icon and name (208 wide), no start button in it; a second row shows the sidebar
  as icons only (72 wide). With the named sidebar the opened mail has about 270 of
  1200 units left and its subject wraps.
- Sidebar form settled (design question 28, "Always names"): the desktop sidebar lists
  all apps with icon and name at every window width. The squeezed content on a narrow
  window is accepted with it; how the content adapts there is still to be designed.
- Next step (design question 29, "More comments first"): the design file with round 25
  was put in the airdrop folder `2026-12-15-aio-design-round-25` on 2026-12-15 for
  the user to comment on in figcraft; Foundations start only after that.
- The user's comments on round 25, made in figcraft on 2026-12-15 (their copy is kept at
  `~/figcraft/aio-commented-2026-12-15-round-25/aio.figcraft`):
  1. Mobile home, on the header: "remove back/forward buttons"
  2. Mobile home, on the ask bar: "Drawer should be placed after the agent input"
  3. Desktop home, on the sidebar: "On desktop move the home button to the sidebar"
  4. Desktop inside an app, on the opened mail: "Do render mail as a chat but bigger, this
     to make it more clear in bigger threads. Email stuff must also still be visible"
- Sketch round 26 (board "Thread sketches 26", generator `sketches_thread.py`): the four
  comments worked in. 1: the phone's header has the start button and breadcrumbs only;
  the desktop's header still has back and forward (Claude's reading, to be confirmed).
  2: the ask field comes first and the drawer's edge with its handle sits below it at
  the foot of the screen; pulled up, the field rides on top of the app list. To verify
  on the device: Android's gesture navigation owns a strip at the bottom edge, so the
  handle must stay above it. 3: Home is the first row of the desktop sidebar, and the
  desktop header has no start button. 4: an opened mail is a thread of large bubbles,
  others' from the left with avatar, the user's own from the right and tinted; each
  shows sender, address, recipients, time and attachment; the subject, mail count,
  archive and delete stay on top, reply, reply all and forward at the foot. A fifth
  phone screen shows the thread. Desktop drawn 1440 wide instead of 1200.
- Back and forward settled (design question 30, "Everywhere"): no back and forward
  buttons on the phone or the desktop. The header is the start button plus breadcrumbs
  on the phone and breadcrumbs alone on the desktop, where Home is in the sidebar. This
  replaces the back/forward part of the answer to question 27.
- Sketch round 27 (board "Crumb sketches 27", generator `sketches_crumbs.py`): the two
  desktop screens of round 26 with the breadcrumbs alone in the header, light and dark.
  The phone screens of round 26 stand as they are.
- The user on rounds 26 and 27 (answer to design question 31): "On mobile you move the
  agent input up with the drawer, this should not happen. Email is now too much chat,
  move it back a little to email. In mail on mobile make sure the respond field and
  agent field are two different fields."
- Sketch round 28 (board "Mail sketches 28", generator `sketches_mail.py`): the three
  remarks worked in. The ask field keeps its exact place when the drawer is pulled up:
  the drawer rises behind and around it and its app list scrolls above the field. An
  opened thread is a stack of full-width mails, each headed like a mail (avatar, sender,
  address, recipients, time), the user's own tinted but not moved to the right; no
  bubbles. Replying happens in a reply box of its own above the agent's field: a plain
  bordered composer with reply all, forward and attach tools and a Send button, on the
  phone and the desktop; the agent's field stays the one-line field with the gradient ring.
- The user on round 28 (answer to design question 32): "On mobile you placed the agent
  field on top of the open drawer, it should be positioned like the other home elements,
  stop putting it on top of the drawer. In mail the difference between senders is too
  little."
- Sketch round 29 (board "Sender sketches 29", generator `sketches_senders.py`). Drawer:
  a solid sheet that slides up over the home screen; the ask field is a home element and
  is covered by the sheet like the widgets and the suggested apps (drawn halfway and
  open). Consequence to confirm: the open drawer shows no ask or search field. Mail, two
  ways to tell senders apart: A, the user's own mails set in from the left and everyone
  else's from the right; B, a colour per correspondent on the avatar and down the mail's
  left edge (teal and violet in the sketch, the user's own in the accent), all mails
  full width.
- Drawer on the phone settled (design question 33, "Yes, plus a search in the drawer"):
  the drawer is a solid sheet that slides up over the home screen and covers the ask
  field, which is a home element like the widgets. The open drawer has its own plain
  search line under "All apps" that only filters the app list; it is not the agent's
  field and has no gradient ring.
- Mail senders settled (design question 34, "A, own mails set in"): no colour per
  correspondent. The user's own mails are tinted and set in from the left; everyone
  else's start at the left and end earlier.
- Sketch round 30 (board "Search sketches 30", generator `sketches_search.py`): every
  screen as it stands after questions 30 to 34, light and dark: phone home, drawer
  halfway and open with its "Search apps" line, inbox, opened mail, edit widgets;
  desktop home and opened mail.
- The user on round 30 (answer to design question 35): "On mobile in mail, I don't like the
  double inputs. Make the agent one dialog or sidebar or something"
- Sketch round 31 (board "Agent button sketches 31", generator
  `sketches_agent_button.py`), phone only: the opened mail has one input, the reply box.
  The agent sits behind an "Ask" button at the right of the header (the ask field folded
  up, with the gradient ring) and opens over the dimmed screen, drawn two ways: A, a
  dialog from the bottom; B, a panel from the right like the desktop's. Both hold the
  conversation, a close button and the ask field. A fourth screen shows the inbox with
  the same button instead of the ask field, for the question of where the button applies.
- Agent on the phone, form settled (design question 36, "A, dialog from the bottom"): the
  Ask button opens the agent as a sheet from the bottom over the dimmed screen, with the
  conversation, a close button and the ask field.
- Where the Ask button applies (design question 37, "Every app screen"): inside any app
  on the phone the agent is the Ask button in the header; only the home screen keeps
  the ask field at the foot. The desktop keeps its standing agent panel.
- Sketch round 32 (board "Ask sketches 32", generator `sketches_ask.py`): every screen
  as it stands after questions 36 and 37, light and dark: phone home, drawer open,
  inbox with the Ask button, opened mail, agent opened as a dialog, edit widgets;
  desktop home and opened mail.
- Design question 38 ("Stop here for now"): nothing more is drawn until the user says so.
  Round 32 is the current state; Foundations have not been started.
- Components, first pass (2026-12-15, Components page, board "Components 1", generator
  `components.py`): the user asked for all components on a dedicated page, those the screens
  of round 32 use and those the agent and the apps will need, checked against the
  alternative libraries. Compared: forui 0.28.1 (57 widgets), shadcn_ui 0.61.2 for Flutter
  (36), shadcn/ui web (66) with AI Elements (21), and the A2UI / Flutter GenUI basic catalog
  (18), read 2026-12-15. 60 component sets in 7 groups (basics, actions, inputs, navigation
  and shell, content, feedback and overlays, the agent), each with Theme=Light/Dark as a
  variant property beside its states; an inventory table on the board says where each is
  used and which libraries have one, plus what was not taken and why. Claude's choices, not
  yet seen by the user: errors and failures get an icon and words but no new colour; the
  confirm card is solid, framed in the text colour and marked "Prepared by AIO, runs only
  when you confirm" so it cannot pass for the agent's writing; theme is a variant until
  Foundations turn the colour roles into variables with light and dark modes.
- The user on the components (2026-12-15): "I made the choice for a very monochromatic design
  but the main actions like the send button for emails could use an accent color."
- Sketch round 33 (board "Action sketches 33", generator `sketches_action.py`): one accent
  on the main actions only (Send in the reply box, the confirm card's Send, the dialog's
  main button), four candidates on the opened mail (phone light and dark, desktop light):
  A blue, the same as new; B teal; C violet; D green. All reach 5:1 or more against their
  label in both themes. Everything else stays monochrome.
- Main action colour settled (design question 39, "A Blue, shared with new"): main
  actions take the blue that marks new (light #2563EB with a white label, dark #7FB0FF
  with #111113). Blue now has two jobs: new as a dot, a main action as a solid button.
  Applied on the Components page (Button Primary, the composer's Send, the confirm card's
  Send); selection states (checkbox, switch, chosen day, tabs) stay monochrome.
- Destructive actions settled (design question 40, "No, keep it plain"): a destructive main
  action (Delete, removing an account) is a solid button in the text colour, black in
  light and white in dark, never blue, so blue always means go ahead or new. On the
  Components page as Button Kind=Destructive, used by the dialog.
- Agent chat components (2026-12-15, the user: "Add more components for the agent chat"): the
  Agent group on the Components page grows from 5 to 17 sets. New: agent header (new
  conversation; close on the phone), context chip (the screen Ask was pressed on, can be
  dropped), suggestions for an empty conversation, thinking, steps (folded list of what the
  agent searched and read), answer with numbered citations and a streaming state, sources
  (numbered, each opens its mail or day), choice reply (the agent asks back; a choice only
  answers), agent screen (glass, labelled "Shown by the agent", display and links only),
  agent error (offline, provider down, a screen the runner refused), answer actions (copy,
  ask again), and the desktop's standing agent panel. Changed: the busy ask field ends in a
  stop control; the confirm card has kinds for a mail, an event and a delete, the delete
  one with the plain destructive button. Claude's choices, not yet seen by the user.
- Next step (design question 41, "Review components"): the design file with the Components
  page (72 sets) was put in the airdrop folder `2026-12-15-aio-components` on 2026-12-15
  for the user to comment on in figcraft; Foundations, the Screens page and the spec wait.
- Components approved (2026-12-15, the user: "components are approved"): the 72 sets of the
  Components page stand as drawn, including Claude's choices listed above (errors with an
  icon and words but no colour, the confirm card's look, the agent chat components).
- Foundations (2026-12-15, design question 42, the user: "Foundations"): the Foundations page
  holds the tokens as figcraft variables and styles. Colour: 27 variables with a Light and a
  Dark mode, in groups Background, Glass, Ink, Signals, Agent and Faded; tint, the pressed
  fills and the faded ones are derived from other tokens (a blend or an alpha), so they follow
  them. Size: spacing scale 2 to 28 and radius scale 2 to 20. Type: 22 Manrope text styles,
  the sizes and weights the approved components use (7 to 28), two of them paragraph styles
  with 150% lines. The values are those of the approved components; nothing was redrawn.
  The Components page dropped its Theme variant: each set is drawn once, bound to the tokens,
  with its instances beneath it in a frame in the Dark mode. Spacing and radii off the scale
  (odd steps, halves of pills and dots) stay plain numbers. Claude's choices, not yet seen by
  the user: the token names, the two scales, the type scale taken as drawn.
- Screens (2026-12-16, the user chose "Screens page"): the Screens page holds the screens of round 32
  built from instances of the approved components on the tokens: on the phone Home, Drawer open,
  Inside an app, Opened mail, Agent opened and Edit widgets; on the desktop Home and Opened mail.
  Each is drawn once in light; the dark rows are copies in a frame in the Dark mode. To show any
  app in a component (the user chose "Add an App swap"), the app glyphs became a set "App glyph" (12
  apps in five sizes and inks), and App icon, Drawer row, Sidebar row, App tile, Widget, Option
  row, List row and Context chip got an instance swap property "Icon" (named so because Widget and
  Context chip already have a variant property "App"); they render pixel-identical to the approved
  ones. Text action became a row that hugs its label, so "Done" fits; also pixel-identical. Claude's
  choices, not yet seen by the user: the thread subject at 16 Bold (round 32 drew 18 and 20, which
  are not on the type scale); on the desktop Home the agent panel has no context chip and the
  placeholder "Ask or search"; the drawer's heading reads "All apps" without the count.
  The user on 2026-12-17, after the whole file was airdropped to them: "Design looks good".

## Build order (planned with the user from 2026-12-17)

- Milestone 0 is the whole component library in the gallery with
  screenshot tests, each reviewed by the user on phone and desktop, before the thin slice
  (the user, 2026-12-17: "All 20 before milestone 1", over Claude's recommendation to build
  them per milestone).
  "Whole" means all 72 sets of the approved Components page, catalog 1 of SPEC 5.4
  (the user, 2026-12-17: "All 72", asked after Claude found 72 sets, not about 20).
  Dependencies approved by the user on 2026-12-17 ("Add all of them"): serde 1.0.230,
  serde_json 1.0.157 and schemars 1.2.3 (Rust, built in the rust:1.99 podman image),
  quicktype 26.0.0 through npx, lucide_icons_flutter 4.0.5, Manrope bundled (OFL);
  screenshot tests are flutter_test golden files.
  Milestone 0 starts with the catalog's typed component structs in `aio-protocol` and the
  Dart types generated from them, so the gallery's components take the props the apps will
  send. Running the gallery on the phone and on NixOS also tries Flutter on GrapheneOS
  without Play services and on the user's desktop early (Claude's spec choices, following
  from this).
  Built 2026-12-18 and reviewed by the user in the web build of the gallery, since this machine
  has no Android or Linux toolchain (the user, 2026-12-18: "Hard to test in the browser but
  they look good so continue"). The native trial on GrapheneOS and NixOS moves to milestones
  1 and 3.
- Milestone 1 is a thin slice end to end (the user, 2026-12-17: "Thin slice"): `aio-protocol`,
  the runner, `aio-app`, the Mail app reading a fixture mailbox from a fake IMAP server (so
  no real mail lands on an unencrypted dev disk), and the desktop client showing the inbox
  over mutual TLS with one dev-paired certificate. Unlock, pairing and real Proton come
  right after.
- Milestone 1 covers the inbox, opening a thread, and mark as read or unread (the user,
  2026-12-17: "Read plus one action"). The one action proves action ids, applied-once
  (Rule 5) and the instant result with correction; sending waits for milestone 2.
- Milestone 1's tools (the user, 2026-12-18): the crates tokio 1.54.2, rustls 0.23.49 (ring
  provider), tokio-rustls 0.26.6, tokio-tungstenite 0.30.0, json-patch 6.0.0, rusqlite
  0.44.0, uuid 1.29.3, async-imap 0.12.0, mail-parser 1.0.6 and insta 1.49.0 ("Add all");
  the client writes UUIDv7 and the JSON patch applier itself. The fake IMAP server is the
  dovecot/dovecot 2.4.5 image with a fixture Maildir ("Dovecot container"). The user runs the
  desktop client from a Nix flake dev shell ("Nix flake"). The dev certificate's key is made
  by the client and kept in the OS secret store through flutter_secure_storage 11.2.0 ("OS
  secret store"); its fingerprint goes into the dev runner's device list by hand.
  The key is Ed25519 from cryptography 2.9.0 (the user, 2026-12-18: "Add cryptography"), wrapped
  in a self-signed certificate by the client's own code.
- Trying milestone 1 from the Mac (the user, 2026-12-18): "Build macos target using github ci.
  Create a rolling release for development for macos, android and linux". The code goes to
  the public repo ("The public repo"); a workflow builds the three on every push to main and
  replaces one pre-release tagged `dev`. The APK is signed with one kept key that lives only
  in the repo's Actions secrets ("One kept key"). Release builds carry no server: the first
  start asks for the runner's address and certificate fingerprint ("Typed on first start").
- The user's first look at milestone 1 on the Mac (2026-12-18): "UI still needs some work".
  Fixed to the approved desktop Opened mail screen ("Match the design"): the inbox list (300
  wide) beside the reading pane, the desktop header (trail only), the thread head (subject
  16 bold, the mail count muted, icon tools), the reading pane's padding, the mail body's
  HTML, and the window title. The composer and the agent panel wait for milestones 2 and 4.
  Home stays a placeholder until its milestone ("Later"), drawn like the design's empty
  state.
- Milestone 2 is real mail, safely (the user, 2026-12-17: "Real mail, safely"): the unlock
  service, the encrypted volume and pairing, then the real Proton connector through Bridge,
  with sending and the outbox. At the end the user reads and sends their own mail in AIO on the
  desktop, with Rule 1 and Rule 6 in force.
- Milestone 2's tools (the user, 2026-12-21):
  - Bridge sign-in goes through Bridge's gRPC service on its Unix socket, so login and 2FA are
    AIO screens ("gRPC, AIO screen"): tonic 0.14.11, prost 0.14.6 and tonic-prost-build
    0.14.11, with protoc only inside the build container. Bridge v3.27.2 serves gRPC from
    its Go binary and its Qt GUI is a client of it (`internal/app/app.go`,
    `internal/frontend/grpc/service.go`); a headless run is still to try.
  - The unlock service's HTTPS is hyper 1.13.1 with hyper-util 0.1.22 ("hyper"). The
    server certificate is made by rcgen 0.14.12 ("rcgen").
  - Sending is lettre 0.11.26 over Bridge's SMTP ("lettre").
  - CI builds aio-unlock into the `dev` release and pushes the AIO and Bridge images to
    ghcr.io; an install script on the server fetches them and writes the Quadlet units
    ("CI builds them").
  - The Bridge image is AIO's own: Debian with Proton's signed .deb, checked against
    `bridge_pubkey.gpg`, plus pass and gpg for Bridge's keychain, its store on the volume
    ("Own, from Proton's .deb").
  - The client's outbox is in sqlite3 3.9.3, each row encrypted with AES-GCM through
    cryptography ("sqlite3 package").
  - Add device shows a QR code already in milestone 2, through qr_flutter 4.1.0 (last
    published 2023-05-14), beside the text to type ("QR now"); scanning comes with the phone.
  - This machine has no KVM and podman runs rootless, so the real LUKS open, mount and
    `systemctl start` are tested with stand-in commands here and run for real first on the
    user's server.
- Decisions while building milestone 2 (the user, 2026-12-21):
  - Pairing codes stay out of the unlock service's logs and files, like the passphrase
    ("Codes stay out too"); a first-device code made on the console waits on tmpfs in
    `/run/aio-unlock/`. `GET /v1/devices` joins SPEC 2 ("Add to SPEC").
  - An action whose params hold secrets (the Proton sign-in) is declared `secret`: the
    runner stores its id and result, never its params, and never replays it after a crash
    ("Never store them").
  - protoc comes from Debian's protobuf-compiler in AIO's Rust build image ("Debian
    package"). Bridge's GPLv3 `bridge.proto` is not kept in the repo: the build fetches it
    from the pinned v3.27.2 tag and checks its SHA-256 ("Fetch at build time").
  - Devices is a row in the desktop sidebar below the apps ("Keep the sidebar row").
- Milestone 3 is the phone (the user, 2026-12-17: "Phone"): mail on Android, with the
  background connection and its notifications, NetBird always on, pairing a phone and
  running on GrapheneOS without Play services, which settles the riskiest items of "To
  verify before building".
- Milestone 4 is search and the agent (the user, 2026-12-17: "Search and agent", over
  Claude's recommendation of chats): the central tantivy index and the agent with its
  confirm rules (Rules 2 and 3), over mail alone at first.
- Then milestone 5 Signal, milestone 6 Calendar and Contacts, milestone 7 WhatsApp
  (the user, 2026-12-17: "Signal, Cal/Contacts, WhatsApp"): WhatsApp's suspension risk and its
  Go connector come last, once everything else is stable.

## Rules that must hold

1. Before unlock, no content, no secret of AIO and no outside program's data is readable
   on the server; only the unlock service's own settings and the paired-device list are
   [9, 35].
2. No change prepared by the agent runs without the user's confirmation on a card drawn by
   the runner [7, 34].
3. An agent-written screen that references a changing action is rejected [34].
4. A process receives only its own secrets [6, 24].
5. An action id is applied at most once (critic finding 6, confirmed by the user 2026-12-17).
6. A device that is not paired, or was removed, receives nothing new [11, 36].
7. A crashing app or connector does not stop the others [6, 24].
8. Adding an app or connector that uses existing components needs no client update and no
   runner restart [4, 6].
9. A client is never sent a component its catalog version lacks (critic finding 10,
   confirmed by the user 2026-12-17).

The second critic judged these rules only partly testable as stated. Before tests can be
written the spec must define: what counts as confirmation (rule 2), where the
reading/changing mark comes from and what "references" means (3), the mapping from
keychain entries to processes and the file access rules (4), when an id counts as applied
at the outside service and how long ids are remembered (5), what an unpaired device is
answered (6), what "does not stop the others" means in time (7), app registration (8),
and the catalog version scheme with the fallback for a missing component (9).

## Open, for the spec

- Connector contracts per kind (Mail, Calendar, Contacts, Chat).
- The envelope and versioning of the messages; how an app registers with the runner; what
  happens when client and runner versions differ.
- Screen format details: elements, state, bindings, actions, patches; the component
  catalog.
- The unlock service: how it opens the volume and starts the containers, how it knows the
  paired devices before unlock, the "AIO is locked" notice. (Attempt delay settled
  2026-12-17.)
- The messages on the WebSocket. (Pairing settled 2026-12-17.)
- Each app's database and how its copy is kept in step with the service. (Settled
  2026-12-17: everything is kept.)
- Outbox: clash rules per action. (Lifetime settled 2026-12-17.)
- Several clients at once: how a change on one reaches the other's open screen. (Settled
  2026-12-17: any paired device may unlock; see Deployment and unlock.)
- Agent: the default model per adapter, the price table and step limit values, where its
  conversations are stored. (Settled 2026-12-17: providers, monthly cap.)
- What exactly is stored on a device.
- Work access when it is taken up: app passwords, Slack internal app, user-token approval.
- Search: what each app sends to the index, and how deletes reach it.
- How Proton Bridge signs in without a screen; how the Proton calendar and contact entries
  are exported and imported into Radicale. (Settled 2026-12-17: Radicale is reached only
  through AIO; no DAVx5 on the phone.)
- Dart libraries for the device key store and encrypted store.
- Tests: conformance fixtures shared by Rust and Dart, an injection test for the agent,
  the unlock sequence, thresholds measured on the phone, recorded fixtures for whatsmeow
  and Bridge.

## To verify before building

- Android background connection (critic finding 7). Researched 2026-12-14, quotes in
  `research/r9-fgs.md`: Android limits only the dataSync and mediaProcessing
  foreground-service types to 6 hours per 24; no limit is stated for remoteMessaging,
  connectedDevice or specialUse, and `flutter_foreground_task` can declare all of them.
  GrapheneOS's FAQ calls a foreground service with an optional battery optimisation
  exception "the proper approach" and names Signal and FairEmail as examples; without the
  exception, delivery is delayed while the phone is idle. Still to try on the phone: which
  type fits, and a connection held for 24 hours.
- One store written by a background and a foreground part of the Dart client.
- Whether the Flutter app runs on GrapheneOS without Google Play services (not settled in
  the research).
- Flutter on the user's NixOS desktop: fractional scaling fonts, window decorations, input
  methods, screen reader [13].
- NetBird on the phone at all times; Android allows one VPN app at a time [11].

## Standing as decided, questioned by the critic

- One process per app and per connector, with the runner relaying (critic finding 13
  called it more than the goals need). The user chose it in decisions 6 and 24; it stands
  unless the user reopens it.
