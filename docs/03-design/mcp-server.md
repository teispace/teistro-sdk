# `teistro-mcp`: the SDK as tools an agent calls

Status: `built`, decided 2026-10-10; every step of §6 built, §7's P1 to
P10 with it. Closes Q35 (`QUESTIONS.md`), which the
maintainer deferred to the end of the plan and then handed over to be
researched and decided (2026-10-07). The order of work is §6.

A model asked for a nakshatra answers from memory, with no ayanamsha
named. A tool that computes it answers with the settings hash, the input
hash and every convention applied (ADR-0020), which is the part a model
drops. This page is how the SDK becomes such a tool without becoming a
second product.

## 1. The protocol, as it stands

The Model Context Protocol's current revision is **2026-07-28**. It
removed the session: there is no `initialize` handshake, every request
carries its protocol version, client identity and capabilities in
`_meta` (`io.modelcontextprotocol/protocolVersion`, `…/clientInfo`,
`…/clientCapabilities`), a server **must** answer `server/discover`, and
every result carries `resultType` (`"complete"` for an ordinary one). A
version the server does not speak is `UnsupportedProtocolVersionError`,
code −32022, with the versions it does. `tools/list` results are
cacheable and carry `ttlMs` and `cacheScope`, and should list tools in a
deterministic order. `ping`, logging and the server-initiated requests
went; logs go to stderr on stdio. A tool failure the model can act on is
a result with `isError: true`, not a JSON-RPC error; an unknown tool or a
malformed request is −32602.

Clients still speak **2025-11-25**, the handshake revision: `initialize`,
`notifications/initialized`, `ping`, and results with none of the new
fields. The revision calls a server that answers both *dual-era* and
allows it: a request carrying the modern `_meta` is served statelessly,
and `initialize` selects the legacy revision for the rest of the stdio
process.

Sources: the specification's changelog, its versioning page, and its
`server/discover` and tools pages (modelcontextprotocol.io,
`specification/2026-07-28`).

## 2. Decisions

**D1. A local stdio binary first, dual-era.** `teistro-mcp` runs as a
child process of the agent's host, as every desktop and coding agent
starts a local server, and speaks both 2026-07-28 and 2025-11-25. A
hosted HTTP service is not this project's to run; because the modern
revision is stateless, the same dispatcher answers Streamable HTTP when
someone wants to host one, so nothing here forecloses it.

**D2. It calls the Rust façade, not the C ABI.** The server is Rust and
the façade is the SDK's Rust API (`rust-consumer-surface.md`); going
through `ts_*` would mean decoding blobs back into the values the façade
already returns. Q35's "a sixth emitter" was written when the C ABI was
the only surface; it is the right shape for a server in another
language and the wrong one for a Rust server.

**D3. A tool is a request record the façade already reads.** Every area
that a binding reaches with one JSON record (`ResearchRequest`,
`PakshiRequest`, `RashifalBatch`, `NumerologyRequest`, `NaamRequest`)
is a tool whose arguments are that record, refused by the same reader
under the same field names. So the tool list is not a second list of
the SDK's operations to keep equal by hand: a tool is a row naming an
existing reader, and a gate (§5) holds the rows to the façade's request
types both ways.

**D4. Every answer is the envelope.** `structuredContent` is the
answer's `{value, provenance}`, exactly the canonical JSON a binding
reads, and the text content is the same JSON, as the revision advises
for older clients. Nothing is summarised: a summary is a reading, and
the readings are the SDK's to make (`interpret`).

**D5. Each call names its settings.** A stateless protocol cannot rely
on a context opened earlier, so every tool takes optional `profile`,
`settings` (a patch over the profile, as `ContextBuilder::settings_json`
reads it) and `locale` beside its record. Each scope is derived from one
base context per provider (`settings-and-profiles.md` §5, "Per call"), so
a new patch opens no engine, and the server keeps the scopes it has
derived keyed by those three, which is a cache and not state: no answer
depends on what was asked before. `settings.describe` answers
the shipped profiles and the settings patch's JSON Schema, derived by
schemars from the patch type itself, so every knob comes with the
documentation its field carries; an agent finds a setting rather than
guessing one, and the `settings` argument of every tool is checked by
the same schema.

**D6. Nothing reaches the file system or the network.** A provider
plugin is a library the process loads, so it is chosen by the server's
command line (`--plugin PATH`, with `--ephemeris` the fallback behind
it), never by a tool argument: an argument naming a path would let a
model load code. The built-in ephemeris is the default. Every tool is annotated read-only, idempotent and closed
world.

**D7. A refusal is a tool error the model can correct.** The SDK's
refusals already name their field, the range and a hint
(`developer-experience-mandate`); the server returns them as `isError`
results whose structured content is `{status, field, message, hint}`,
so a model retries with the field fixed. JSON-RPC errors are kept for
the protocol's own failures.

## 3. The tools, by step

| tool | the record | built |
|---|---|---|
| `research.study` | `ResearchRequest` | step 1, built |
| `almanac.pakshi` | `PakshiRequest` | step 1, built |
| `chart.rashifal` | `RashifalBatch` | step 1, built |
| `numerology.profile` | `NumerologyRequest` | step 1, built |
| `matching.naam` | `NaamRequest` | step 1, built |
| `settings.describe` | none: the knobs and the profiles | step 1, built |
| `settings.checkProfile` | `{profile}`: a consumer profile's document, checked over the server's own | built (SR-109, `settings-and-profiles.md` §3.2) |
| `settings.explain`, `settings.diff` | `SettingsQuery`: groups or knobs; each knob's layer, citation, what it moves and its effect note, and the knobs on which the scope and `other` part | built since (`settings-and-profiles.md` §3.5) |
| `chart.found` | `FoundRequest`: when, where, the sections and each family's record | step 2, built |
| `almanac.days` | `DaysRequest`: a range of days, the place and clock, and what is asked beside them | step 2, built |
| `time.resolve` | `ResolveRequest`: a civil date and time and a zone | step 3, built |
| `time.civil` | `CivilRequest`: an instant, a zone and a calendar | step 3, built |
| `time.convert` | `ScaleRequest`: an instant and two scales | step 3, built |
| `calendar.convert` | `CalendarRequest`: a date and the calendar wanted | step 3, built |
| `engine.manifest`, `engine.call` | `ManifestRequest`, `EngineCall`: the engine passthrough (ADR-0030) | step 3, built |
| `engine.<name>` | one per operation a `--plugin` engine's manifest lists | step 3, built |
| `almanac.ashauch` | `AshauchAsked`: a death or a birth, the family's relation and the place | built since (`ashauch.md`) |
| `almanac.firstYear` | the first year's shraddhas after a death | built since (`shraddha.md` §3.3) |
| `almanac.publishedReasons` | why a published day is the day it is | built since (`published-overrides.md`) |
| `almanac.sankalpa` | the time a sankalpa recites at an instant and a place | built since (`sankalpa.md`) |
| `almanac.navatara` | `NavataraRequest`: a birth star, whose navatara chakra is answered | built since (`navatara-chakra.md`) |
| `almanac.skyView` | `SkyViewRequest`: a place and an instant, the grahas and stars to place, the steps and the air | built since (`sky-view.md`) |
| `almanac.skyPose` | `skyView`'s request and a `pose`: the camera's line of sight, roll, field and aspect | built since (`sky-pose.md`) |
| `almanac.limbAngles` | `LimbAnglesRequest`: one to 4096 instants and a place | built since (`panchanga-reach.md` §3) |
| `almanac.blackouts` | `BlackoutsRequest`: a range of days, a clock and the kinds wanted | built since (`panchanga-reach.md` §2) |
| `almanac.aayadi` | `AayadiRequest`: a system and a building's two sides, read by remainders | built since (`aayadi.md`) |
| `almanac.cells` | `CellsRequest`: a range of dates in any shipped calendar, a place, a clock and optionally festivals; what a month grid prints of each date | built since (`month-cells.md`) |
| `naming.syllables`, `naming.read`, `naming.check`, `naming.of`, `naming.suggest` | the naming requests: a pada's syllables, names read and checked, a birth's names, a book's suggestions (a book carried whole: an MCP context keeps no loaded book, so `naming.load` is no tool) | built since (`namakarana.md` §10) |
| `intl.lexicon`, `intl.lookup` | `LexiconRequest`, `LookupRequest`: a locale's names for every catalogue member, and the members a text may name | built since (`lexicon.md` §1) |
| `intl.dates` | `DatesRequest`: the Bikram Sambat and Gregorian dates a text names, every reading of each | built since (`lexicon.md` §2) |
| `verify.claims` | `ClaimsRequest`: what a text claims of the time, judged against the sankalpa at an instant and a place | built since (`lexicon.md` §3) |
| `verify.issue`, `verify.receipt` | `IssueRequest`, `Receipt`: a record's answer with its receipt, and a receipt answered again under its own settings and compared, the attester of an OKF attested computation | built since (`receipts-and-datasets.md` §1) |
| `almanac.elect` | `ElectRequest`: the times a muhurta rule set leaves over a range, ranked, each with the clauses for and against it | built since (`election-search.md`) |
| `almanac.observance` | `ObservanceRequest`: when an observance falls under each tradition, paired, and why they part; a tradition reckoned `OTHER` under the context `other` names | built since (`observance-finder.md`) |
| `almanac.people` | `PeopleRequest`: a day for up to 50 births, each one's dasha, gochar, hits, tara and the Moon's house | built since (`people-digest.md`) |

Step 2 needed the chart's composition in the façade. Until it was built,
`ts_chart_found` composed a chart's families inside the boundary crate
(`crates/ffi/src/chart.rs`), beside the blob it encodes, so a `chart.found`
tool would have been a second copy of that composition. The
composition moved into `teistro` behind a chart record that reads from
JSON, the boundary reads its C request into the same record, and both
the boundary and the server call it, which removed the copy the
boundary kept.

**Built so far (2026-10-10).** `teistro::ChartRecords` holds the
records a chart request carries beside its sections, each read by its
own reader. `ChartArea::compose` founds the charts, widens the request
by what the records read off them, and answers every section as
`Composed`. Today that covers the rules and plans, Sade Sati, transits,
hits, dignities, fortitudes, lots, considerations, perfection,
matching, SVG, KP, prashna, remedies, Lal Kitab, rectification, the
annual charts (`varsha`) and the Western tables. The boundary reads its
C strings into the records and encodes what `compose` answers, so it
composes no section of its own; the blob did not move a byte, which the
ABI and parity suites hold.

`ChartRecords::read` is the one place a record's name meets its reader:
`ChartRecords::NAMES` lists the names every binding writes, and the
boundary reads each C field through it, so a record's reader is named
once. `teistro::FoundRequest` reads a whole chart request from JSON,
spelt as the other request records are: `instant` or `instants`, the
place and clock, the catalogue keys, a `true` flag for each section and
each record by its name. `chart.found` is that record: it answers the
chart documents as `charts` and each table a row a chart, with the
batch's provenance as the answer's.

`teistro::DaysRequest` reads a range of days the same way: `first` and
optional `last` in a `calendar`, the place and clock, a `muhurta` and a
`festivals` record by their names, and `true` flags for the lunar
`years`, the `eclipses` and each day's `nepalSambat` date.
`AlmanacAnswer::sections` writes every section asked beside the days in
full and seals each over what it writes; the boundary's
`ts_panchanga_days` encodes those sections and `almanac.days` answers
them, so the two share one writer. `almanac.days` answers the days,
their own hashes and each section as its own `{value, provenance}`,
with the days' provenance as the answer's; a section not asked is left
out. The third gate holds the table (§5).

Step 3's time and calendar tools read a record each, spelt as the others
are: a zone as `ZoneSpec` serialises, which is how a stored chart keeps
it, and a scale by its key. They answer without an envelope, as
numerology does, because each answer already names what produced it:
the zone resolution carries the database's version and what each policy
did, and a conversion carries the Delta T with its model and source.
The engine passthrough has one loader. `load::Adapter` in the port
(feature `load`, native only) opens an adapter, and each provider it
binds holds the library open itself, so the C boundary lost its
separate keep-alive slot and a handle and its contexts drop in any
order. `ts_provider_load` and `--plugin` both call it. The server
computes with the plugin first and `--ephemeris` behind it, lists each
operation the engine's manifest names as `engine.<name>` with its
supplied parameters as the input schema (an out parameter is the
engine's to fill; a name an SDK tool holds stays reachable through
`engine.call`), and seals every engine answer with a provenance naming
the engine and the operation as its step. `crates/test-adapter` is the
analytic test provider as a real shared library, so the loader, the
boundary and the server each load one on every push, where before only
a machine with Teimeris built did.

## 4. What is not a tool

The lifetime plumbing (`ts_context_new`, the frees, `last_error`), the
pack loader (it takes bytes a model has no business choosing), the
plugin loader (D6), and the blob views. A layout of one's own and a
dasha system of one's own are context configuration, reached through
`settings` when they become knobs and not before.

## 5. Gates

- **Both eras, end to end.** An integration test starts the binary,
  speaks 2026-07-28 (`server/discover`, `tools/list`, a call, an
  unsupported version) and then, in a fresh process, 2025-11-25
  (`initialize`, `notifications/initialized`, `tools/list`, a call), and
  holds every result to the revision's shape.
- **A tool answers as the façade does.** Each tool is called with the
  record the shared example of its area sends, and its structured
  content is compared with the façade's own answer to the bit, input
  hash included.
- **The tool table and the façade agree.** Every JSON record reader in
  the SDK's crates (an `impl T` holding `pub fn from_json`) is reached by
  a tool: called where a tool reads its request (`teistro::records`, a
  chart request's records, a range of days, the server's arguments),
  carried inside a record that is, or listed as no tool's with why. Both
  ways: a listed type a tool reads by its own call, or one with no
  reader any more, fails. Built as the `every-reader-reaches-a-tool`
  lint, which found two readers carried rather than called on its first
  run and was shown red by dropping the days request from its list.

## 6. Order of work

1. The crate and the binary: the dual-era dispatcher over stdio, the
   step 1 tools, D5's settings, D7's errors, and the first two gates.
2. The chart record in the façade, the boundary moved onto it, and
   `chart.found` and `almanac.days`; the third gate.
3. Time, calendar and the engine passthrough.
4. The rest of the protocol (§7): each tool's schemas first, then
   resources, completions and prompts, the limits, progress and
   cancellation, and the HTTP transport.
5. Packaging with the release (Phase 9): the binary in the release
   assets, signed, with an install check and a page in the site's
   guides.

   *Built: the archives.* Each platform row of the release builds
   `teistro-mcp` through cargo-auditable in a cargo build of its own,
   since one build naming the library too would unify the server's
   features into it (the size record measured the C bundle a fifth
   larger when it was one build), holds it to
   the row's glibc floor, and writes
   `teistro-mcp-{version}-{platform}.tar.gz` (the program, its README,
   the terms and its bill), recorded in the platform's manifest, so
   `checksums.txt`, the build attestation and the release upload cover
   it as they cover every archive. `check-package` unpacks it and runs
   the program from there: its version, then one stdio session under
   each revision, each answer held to its shape; the musl rows run it
   in Alpine.

   *Built: the npm launcher.* `@teistro/mcp` runs as `npx -y
   @teistro/mcp`: a launcher depending on one `@teistro/mcp-<platform>`
   package a platform, each carrying the program with `os`, `cpu` and
   `libc` set as the SDK's addon packages are, so npm installs the one
   that matches. The launcher resolves it, passes the arguments, the
   standard streams, the signals and the exit status through, and names
   the package to install when npm installed none. The release publishes
   them after the SDK's packages; `check-versions` holds the launcher's
   manifest to the version and the platform list as it holds the SDK's;
   `check-package` installs the two packages into a throwaway project and
   holds the launcher to the same checks as the unpacked program.

   *Built: the registry's entry.* `crates/mcp/server.json` lists the
   server in the MCP Registry as `io.github.teispace/teistro`, the npm
   launcher its package, with the ephemeris choices and the repeatable
   pack a host may offer. `tests/registry.rs` holds its title, its
   description (the registry's 100 characters, which shortened the
   server's own) and its website to what the server says of itself, and
   its name to the launcher's `mcpName`, which is how the registry
   proves the package is the server's; `check-versions` and `cargo xtask
   version` hold its versions to the release's; the publisher's own
   validator accepts it. The release publishes it last, after npm serves
   the launcher, with `mcp-publisher` pinned by version and digest and
   logged in by the runner's OIDC token.

   *Built: Claude Desktop's bundle.* `teistro-mcp-{version}.mcpb`
   (MCPB manifest 0.3) carries the npm launcher as a `node` server and a
   program a platform for macOS and Windows on both architectures under
   `server/platforms/`, mode 0755. A bundle's configuration chooses by
   operating system and never by architecture, so a `binary` server
   would have needed a universal macOS program and left Windows on Arm
   emulated; the launcher already chooses by both, and Claude Desktop
   brings the Node it runs. `stage` writes it from the platform packages
   and adds it to the registry entry it publishes by its digest, which
   the release serves, attests and lists in `checksums.txt`; the
   official `mcpb validate` and `mcp-publisher validate` accept both.
   `check-package` unpacks a host's bundle and holds it to the same
   checks as the program. The words are the registry entry's, its
   ephemeris a choice in the host's settings, and it declares its tools
   generated, since a plugin changes them.

   *Built: the guide.* `site/content/docs/mcp.mdx` installs the server
   each way the release offers, lists its options and shows a call and a
   refusal with their structured content. `tests/guide.rs` reads the
   page: each call it shows is made and must answer what the page shows
   beside it, and each option it names must be one `--help` lists, so
   the page cannot describe a server that is not the one built.

## 7. The rest of the protocol

Tools are where the protocol starts, not where the server stops. Each
of the 2026-07-28 revision's features (§1 sources, its changelog) is
taken up below or declined with its reason, so the server tracks the
revision rather than a subset of it.

**P1. Each tool states its record and its answer.** A tool's
`inputSchema` gives `request` the record's own JSON Schema, derived by
schemars from the reader's types (a `schema` feature on `teistro`, as
the chart document's types carry one), and its `outputSchema` gives the
envelope with the answer's schema where the answer's types carry one.
The schema is never stricter than the reader (`document-schema.md`'s
rule): a gate sends every tool's example through both and holds that
what the reader takes the schema takes. A model then fills fields it
reads rather than fields it guesses from prose.

*Built.* Every record tool states both; a part whose reader reads no
single type (`chart.found`'s `rules`, a dasha year) is written by hand
beside the type, and a gate lists any left unstated, so none is. The
lint that holds a serialised type to carrying a schema also holds a
field serialised `with` a module to naming the schema it writes. The
whole list measured nearly a megabyte, most of it `chart.found` and its
answer, which is more than a model should read to pick a tool. So the
list is **lean** by default: each record a request carries by name
(`chart.found`'s `kp`, `almanac.days`'s `muhurta`), and the festival
rule language six almanac requests carry (`festivals`, and
`almanac.observance`'s `traditions`, about 400 KB of an 834 KB list
until they were parts), is one line naming `schema.describe` with the part's
own type, the definitions nothing then reaches are dropped,
and no `outputSchema` is listed (the revision makes it optional).
`schema.describe` answers a tool's input and output schemas in full, or
one part's with the definitions it reaches. `--schemas full` lists
everything inline for a client that validates structured content. The
lean list is about an eighth of the full one, a gate holds it under
a quarter, and the server builds it once and keeps it. Every example
holds to both details, and every chart record its reader takes holds to
the full schema and to the part `schema.describe` answers.

*Answers, brief by default* (A2-2, `result-detail.md`). A record
tool's arguments carry `detail` beside `request`, `profile`, `settings`
and `locale`: `brief`, the fields the record declares a reader needs,
or `full`. The server answers brief when a call names none, since an
agent's context is what an answer spends, and `--answers full` changes
that for a client that stores or validates whole answers. The listed
`outputSchema` is narrowed so that both details hold to it, and a test
holds every example's answer at each detail to it.

A call may name `fields` instead, a caller's own mask of the full
answer's paths, each checked against the answer's schema
(`result-detail.md` D6). The `outputSchema` holds a masked value to
nothing narrower than a value (`if` the envelope carries `fields`), since
its shape is the call's, and every other answer to the narrowed schema;
a test holds each example's masked answer to it.

**P2. Resources for what an agent reads rather than computes.** The
catalogue (`teistro://catalogue/{kind}`, a resource template), the
shipped profiles and the settings schema (`teistro://profiles/{id}`,
`teistro://settings/schema`), and the chart document's JSON Schema.
Each is a `CacheableResult` with `ttlMs` and `cacheScope: "public"`:
nothing in them varies by caller.

*Built.* `resources/list` names the settings schema, the document
schema, the catalogue's index, each shipped profile and each catalogue
kind, every one written once per process; the build script carries
`catalogue/catalogue.json` in a kind at a time, so a kind's text is
the file's own. `resources/templates/list` names three templates,
`teistro://catalogue/{kind}`, `teistro://profiles/{id}` and
`teistro://tools/{tool}/schema` (what `schema.describe` answers, kept
once a tool). A resource the server lacks is refused, never an empty
`contents`: `-32602` with the URI under 2026-07-28 and `-32002` under
2025-11-25, as each revision says. Every list is one page, so a cursor
is refused. Gated: every listed resource reads as its list gives it,
every kind the binary compiles is served under its name and number and
none other, and each resource is the answer its tool gives.

**P3. Completions.** `completion/complete` answers a resource
template's `{kind}` and `{id}` and a prompt's arguments from the
catalogue and the profiles, so a client offers the keys the reader
takes.

*Built.* One table holds each template's argument and the values it
takes, and both the template list and the completion read it, so a
completion cannot offer what a template does not take. Values rank by
prefix, then substring, then letters in order, ignoring case. A
prompt's argument completes from its table where one holds it (a
chart's sections, a list completing its last item from those not yet
named; the festival packs) and offers nothing for a date, a time or a
place. Gated: every value a template's completion offers reads.

**P4. Prompts as worked requests.** A prompt is a request the SDK
answers well, written out: a birth chart with its sections, a day's
panchanga at a place, a match between two births. Its arguments are
the fields a person supplies (date, time, place); its messages name
the tool and the record, so an agent learns the record from one that
works.

*Built.* `birth-chart`, `day-panchanga` and `match` read a date, a
time, a zone (an IANA name, a fixed offset or LMT) and a place as text.
`prompts/get` resolves each civil time through `time.resolve` and reads
the record it writes with the tool's own reader before answering, so a
prompt is never a call that fails; its messages give the call as JSON
and link the tool's schemas. A refusal names the prompt's argument, not
the record's field: a thirteenth month is `date`, a latitude of 97 is
`latitude`. Gated: the call each prompt writes is made and answers, a
birth chart's instant is the one `time.resolve` answers, and each
required argument left out is refused by its name.

**P5. Limits.** A request's text, a batch's length and a range of days
are bounded, and the bound is a refusal naming the field and the
limit, not a slow answer: a server a model drives must not be made to
compute a century of days by one typo.

*Built.* `Limits` bounds a message's bytes (`--max-message-bytes`),
the members of any array in a record (`--max-items`), the years of its
windows of Saturn's spells (`--max-years`) and the days a
record's ranges span (`--max-days`), summed over every object holding
`first` and `last` as dates; each is `None`, or `none` on the command
line, for unbounded, and `Limits::default` states the shipped bounds.
They were chosen by timing the release binary: the shipped batch is
found in seconds and the shipped year of days in well under a minute,
where a century of days would take the better part of half an hour. A
transit window (a `hits` section's `from` and `to`, Julian days) is
counted by the days it begins, since its search walks the window day by
day: a year of one chart's hits takes about a second and a half, and the
fuzzer's eighty-four years of Saturn outran its timeout. A window of life
(progressions' `from` and `to`) is not a range of days and is not
counted, since it spans decades by design and costs a day a year. A
window of Saturn's spells (a `sadeSati` section's `from` and `to`) is
counted in years against its own bound (`--max-years`, 150): the search
follows Saturn alone, a century and a half in about four seconds, but
runs on to the ephemeris's edge, and the fuzzer's 670,000 years took the
built-in's whole six centuries past its timeout. A
record past a bound is a `LIMIT` naming the field by its path
(`periods[1].last`, `instants`), the bound and the option; a prompt
writes no such call and names its own argument. The transport stops
reading a line a byte past the message bound and refuses it with a null
id, then reads the next. Gated: each record reading days answers at the
bound and is refused a day past it, the ranges are summed, a window of
life passes, an array is named by its path, and a line past the bound
is refused while the next one answers.

**P6. Cancellation and progress.** `notifications/cancelled` stops a
batch between items, and a call carrying a `progressToken` hears
`notifications/progress` per item on its own response stream.

*Built.* The watch sits on the engine rather than in the SDK's loops:
`ContextBuilder::wrapping` lays a provider over whichever one a chain
opens, under whatever the settings name, and the server's own forwards
every request after a check. Every computation reaches the engine, so a
batch of charts, a range of days, a study and an adapter's own
operations all stop at their next position once cancelled, with no
hook threaded through any loop. The stdio transport reads its input on
a thread of its own and hands a `notifications/cancelled` to
`Server::interrupt`'s handle as it arrives; a cancelled call's answer
is not sent, and a request cancelled before it begins is not answered.
A call whose `_meta` carries a `progressToken` hears
`notifications/progress` while it computes: the engine instants
answered so far (a position request counts its instants, any other
request one), with no `total`, since a call does not know its
count beforehand, and at most one every quarter of a second. Over
Streamable HTTP the 2026-07-28 revision cancels by closing the stream,
which P8 maps to the same handle. Gated through the binary: progress
increases under its token before the answer and an untokened call hears
none, a call cancelled mid-computation is never answered and stops
sooner than a whole call takes, and a cancellation before a request
begins is spent on it once.

**Conformance.** Read against the revision's own pages: a modern request
missing its revision or its client's capabilities is `-32602` naming the
`_meta` field (an unknown revision stays `-32022`), and every modern
result carries `_meta["io.modelcontextprotocol/serverInfo"]`, with the
server's description and website. `server/discover` names its revision
as every request does, a request whose id is null or neither a string
nor an integer is `-32600`, and `subscriptions/listen` is acknowledged
first with an empty filter, since nothing the server lists changes
while it runs, then closed gracefully under the request's id (over HTTP,
both on one event stream). A plugin operation whose name the revision's
tool-name rule refuses is reached through `engine.call` only, and the
lists' cache lifetime falls from a day to an hour once a plugin is
loaded. Gated in `tests/eras.rs`.

Two of the revision's recommendations are declined on purpose. The
stdio transport answers every request it read before its input closed
rather than stopping the running one, since a host that pipes its
requests and closes its end is waiting for the answers. And the HTTP
transport implements no authorization: it checks no credentials,
warns when bound beyond loopback, and leaves callers to whatever stands
in front.

**P7. Long work as a task.** A research study over a large corpus is
the case for the `io.modelcontextprotocol/tasks` extension: the call
answers a task handle, `tasks/get` polls it. Taken up when a study is
measured to outlast a client's timeout, not before.

*Measured (2026-10-19), and so built.* Through the release binary at
the shipped bounds, a `COMPARE` study of 1,000 births over every shipped
rule group took 2.2 s at 999 permutations and 2.5 s at 99,999, and
**431 s at 10,000,000**, the most a test may draw, which no bound of the
server's limits. That is seven times the TypeScript SDK's default request
timeout of 60 s. Progress was heard every 2.3 s on average (191
notifications), but a client resets its timeout on progress only when
it opts in, so the call outlasts a default client.

*Built.* The extension as SEP-2663 finalised it: the server decides per
request, a client declares the extension in its per-request
capabilities and is never sent a task otherwise, and
`server/discover` lists it under `capabilities.extensions`. A
`tools/call` from a declaring client is computed on a thread of its own,
in a fork of the server (the same engine, adapter, tools, packs and
bounds, its own watch and contexts); it is answered as before if it ends
within the server's patience, two seconds unless `--task-after` says
otherwise (`0` for always, however quick, `none` for never), and as a `CreateTaskResult`
(`resultType: "task"`) otherwise. So a quick call costs a declaring
client nothing, and only the long call becomes a task. A cancellation of
the request while it is still waited on passes to the work.

`tasks/get` answers the task with its status, the latest progress as its
`statusMessage`, `pollIntervalMs` of a second, and `ttlMs` unlimited
while it works and its life plus an hour once it ends. A completed task
carries the call's own result, a tool error included, and a failed one
the JSON-RPC error, as the extension separates them. `tasks/cancel` is
acknowledged at once and stops the work at its next engine request,
cooperatively. `tasks/update` is acknowledged, since no task of this
server asks for input.

The refusals follow the extension:
- an unknown task is `-32602` naming `taskId`;
- an undeclaring client's task method is `-32021` with the required
  capability;
- a task method under the handshake revision, or with tasks turned off,
  is `-32601`.

The process keeps the tasks in one store, which every HTTP worker
shares, so a poll finds a task whichever worker serves it. It keeps:
- at most 8 working (a call past that is answered inline, as the
  extension allows);
- 256 ended ones, the oldest dropped first;
- each ended one for an hour.

A task id is 128 bits from the operating system, since the id is all
that stands between one caller's task and another's (the extension's
security note).

Gated in `tests/tasks.rs`:
- a declaring client's call, given no patience, is a handle polled to the
  same `structuredContent` the inline call answers;
- a call within the patience stays inline;
- a tool error completes and a protocol error fails;
- a cancelled task ends `cancelled`;
- every refusal carries its code.

**P8. Streamable HTTP, stateless.** The modern revision has no session,
so the same dispatcher answers HTTP POST: `Mcp-Method`/`Mcp-Name`
headers checked against the body (`HeaderMismatchError`), `Origin`
validated, bound to loopback unless told otherwise, and authorization
left to the host in front of it (the server holds no secret).
`teistro::Context` is `Send` and not `Sync`, so a concurrent HTTP
transport builds a context per worker thread.

*Built.* `--http ADDRESS` serves `/mcp` from `teistro_mcp::http::serve`
on the standard library's sockets alone, so the transport adds no
dependency to audit. Each worker thread builds a server of its own and
answers one connection at a time; a connection the workers cannot take
is `503`. A POST carries one message: the revision header must be
2026-07-28 (another is `-32022`) and agree with the body, and
`Mcp-Method` and, for `tools/call`, `prompts/get` and `resources/read`,
`Mcp-Name` must say what the body does, or the request is `-32020`
under `400` before anything is computed. A notification is `202`, an
unknown method `404`, a foreign `Origin` `403`, `GET` and `DELETE` `405`
(a stateless server opens no stream and keeps no session), a body past
the message bound `413` unread. A call carrying a `progressToken`
answers as an event stream, its progress first and its answer last,
with `X-Accel-Buffering: no` so a proxy does not hold it; any other
answers as JSON. Each peer address may send fifty messages a second
with a burst of twice that unless `--http-rate` says otherwise, counted
once a message is read so its `429` reaches the peer; an `Mcp-Name` in
the revision's `=?base64?…?=` form is decoded before it is compared. A
worker watches the connection while its call
computes and stops the call through the same watch as P6 when the peer
closes, and a closure after the answer cancels nothing later. Gated in
`tests/http.rs` through the binary on a loopback port, each check shown
red by breaking it.

**P9. Extended where the SDK is.** The server reaches what a context
registers, not only what ships: a provider plugin by `--plugin`, an
interpretation pack by `--pack`, a plugin's own functions as tools of
their own and through `engine.call` (step 3), and a context's registered
dasha systems and layouts by their keys. A program embedding
`teistro_mcp::Server` adds tools of its own beside the records
(`Server::with_tool`), answered and listed as the SDK's are, so a
product built on the SDK serves its own operations without forking the
server. A new SDK record is one row in `teistro::records`, and the
server lists it with nothing else changed.

*Built: packs and a program's tools.* `Server::with_pack` (and
`--pack PATH`, repeatable, read once at start) loads a pack into every
context the server builds, in the order given, before the call's locale
is set, since a pack may bring the locale; a file that is not a pack
fails the start, and `settings.describe` lists each pack's locale,
namespaces, entries and digest. Building it found `Provenance.packs`
declared and never filled, so two consumers with different readings got
the same provenance for different words; `Context::pack_stamps` now
fills it on every answer stamped through the context and on every
interpreted chart, which is where a pack's words are said, by locale,
namespaces and digest.

`Server::with_tool` takes a `Tool` (a name, a description, an object
input schema and a handler, with a title, an output schema, read-only
annotations and `in_context` beside them). A name outside the
protocol's tool-name rule, one already listed, or one under a namespace
the SDK lists tools in (`chart.`, `engine.`, …, computed from the list
itself) is refused at registration, so an SDK upgrade can never quietly
shadow a program's tool. A tool `in_context` reads `profile`, `settings`
and `locale` as a record tool does and its handler reaches that context,
with the server's engine, watch and packs, through `Call::context`. The
request bounds hold for its arguments, a refusal its handler gives is
the tool's result with `isError`, and a handler that panics is the
tool's `INTERNAL` refusal while the server answers the next call.
Gated in `tests/packs.rs` and `tests/extend.rs`.

*Built: consumer profiles* (SR-109). `Server::with_profiles` (and
`--profiles PATH`, a JSON array as `options.profiles_json` takes it,
repeatable, every file's documents checked together so one may extend
another's) gives every context the server builds the operator's own
profiles, operator-trusted as packs are. A call's `profile` names one by
id; its locks hold the call's `settings`, refused at
`settings.<group>.<knob>`; `settings.describe` lists them under
`consumerProfiles` with each document's hash; and `settings.checkProfile`
checks a document a model was handed over them without computing,
answering its hash and canonical text or the refusal a context would
give under `profile`. The scope cache's key (profile, patch hash,
locale) already separates them. Gated in `tests/settings.rs`.

*Built: registered keys.* `Server::with_layout` and
`Server::with_dasha_system` (and `--layouts PATH` and `--dashas PATH`,
each a JSON array as the C options take it, repeatable) register a
layout or a dasha system in every context the server builds; each is
checked at start by building a context with it, so a row the registry
refuses fails the start, and `settings.describe` lists them under
`registered`. A chart request names one by its key, bare or full, beside
the catalogue's members: `FoundRequest::from_json` keeps a key no
catalogue has, and `FoundRequest::resolved` reads it through the
context's registries in the order asked, refusing by its place
(`dashas[1]`, `drawings[0].layout`) a key nobody registered or one of
another kind. `chart.found`'s schema takes either, as its reader does.
The JSON readers of both registrations moved from the C boundary into
the façade (`teistro::registrations`), where the boundary and the
binary read them alike. Gated in `tests/registered.rs`, a registered
system checked period for period against its catalogued twin.
A study's dasha takes a registered system too (2026-10-14): `EventStudy`
holds a `DashaName`, `ResearchRequest` keeps a key no catalogue has, and
the area resolves it through the context's keys, refusing at `dasha` a key
nobody registered; each binding's `research.timed` takes it. A varsha's
dashas are Tajika systems with kernels of their own.

**P10. Quick by construction.** The engine is opened once for the base
context, and a scope is derived from it once per profile, settings and
locale, the settings keyed by their canonical JSON's hash so two
spellings of one patch share it. The cache holds sixteen scopes and lets
go of the one used longest ago; a provider that cannot be derived over
(a classical one, under another `frame.siddhanta` or `time.delta_t`) is
built for its scope as before. A tool list
and every resource is computed once per process. A batch is one call
(a grid is one request, `count-the-cost-the-resource-pays`), so an
agent asking for a year of charts pays for founding them, not for
thousands of round trips.

**Declined.** Sampling, roots and logging are deprecated in this
revision; the server needs none (D6: it reads no file the model
names).

**A missing input is asked for** (multi round-trip requests, from
2026-10-30, the application's addendum 2 item 6). A refusal the model
corrects (D7) costs one round trip either way, but a person, not the
model, holds a birth's time or place, so for a client declaring form
elicitation (`elicitation: {}` or `{ "form": {} }`) a record tool refused
for a top-level field its request lacks answers `resultType:
"input_required"` with one form, `inputRequests["teistro.missing"]`. The
form asks for the field the refusal names and every field the record's
schema requires that the call also lacks, each as a form's primitive (a
string with its enum, length and a form's format, a number or integer with
its bounds, a boolean); an object, a list, a value the call wrote wrongly
and a field under one stay refusals. Serde reads the schema's required
fields before the SDK's own checks, so a chart lacking its place and its
instant is asked twice: the place, then the instant. The retry repeats the
call with `inputResponses`, whose accepted content is laid into the
request at those keys, so the server keeps nothing and sends no
`requestState`; an answer is trusted no more than the same value written
in the call. A declined or cancelled form gets the refusal and is not
asked again (`crates/mcp/src/elicit.rs`, `tests/rounds.rs`).

**Trace context** (`traceparent`, `tracestate`, `baggage` in `_meta`,
SEP-414) is accepted and changes no answer: the SDK has no spans and the
server writes no log, so there is nothing to join; a host that wraps the
server in its own span already holds the context.

## Sources

- Model Context Protocol, specification revision 2026-07-28:
  changelog, versioning and compatibility, `server/discover`, tools
  (<https://modelcontextprotocol.io/specification/2026-07-28>).
- ADR-0004 (bindings), ADR-0020 (provenance), ADR-0029 (the engine
  plugged in like a transport); `QUESTIONS.md` Q35.
