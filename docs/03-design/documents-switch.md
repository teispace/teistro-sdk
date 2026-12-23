# The `documents` switch: a typed build without the JSON reader and the hashes

Status: `implemented`, 2026-12-24
([#589](https://github.com/teispace/teistro-sdk/issues/589), SR-190).

A Rust program that calls the typed API hands in values and reads values
back. It writes no document and reads none, yet it carries the code for
both: the strict reader of every type a caller may write as JSON, and the
canonical writer of every type an answer is hashed over. The consumer's
measurement of rc.17, in a full WebAssembly package of 7 172 440 bytes of
code before `wasm-opt`:

| part | bytes of code |
|---|---:|
| the canonical writer, over every type it writes | 339 231 |
| the strict reader, over every type it reads | 254 530 |
| serde's buffer for internally tagged enums, partly the consumer's own | 331 709 |

## Where each is reached from

- **The reader** (`teistro_core::strict`) is called only where a caller hands
  in a document: a `from_json`, a request record, a settings patch, a pack
  written as JSON. Nothing the SDK ships is read through it: the embedded
  tables are read by `serde_json` itself.
- **The writer** (`envelope::canonical_json`) is called in three ways, and
  only the first is in the way of a typed build:
  1. *Stamps.* Every answer's provenance carries the hash of what was asked
     and of the answer. No caller asked for them, so every type of the SDK's
     is linked.
  2. *Identities.* A hash that decides something: whether a pack is of this
     sky, which naming book this is, whether a receipt holds, and the hash
     of the settings, by which a sidecar is held to its context and two
     traditions are known to share a sky. A handful of types.
  3. *A caller's own call* for the text or the hash.

## The design

1. **`documents`, a switch of `teistro`, on by default**, and named by
   `full`, as `locales` is. It turns on `teistro-core/documents`. The
   boundary and the agent server always have it: every binding speaks JSON.
2. **Without it the reader refuses.** `strict::read`, `read_value`,
   `deserialize` and `deserialize_str` answer `UNSUPPORTED` naming the
   feature, and none of a type's reader is linked. `strict::parse` stays: it
   is one function, whatever the type.
   A file the SDK writes and a publisher signs, a zone pack or a published
   set, is data and no request, and two small types: `strict::read_pack` reads
   it in every build.
3. **Without it a stamp is not made.** The stamps go through one function,
   `envelope::stamp`, which is `content_hash` with the switch and
   `Hash::NOT_MADE` without. `Hash::is_made` tells the two apart.
   `Provenance::cache_key` and `answer_key` are left out of such a build, so
   a program that keeps answers under them is stopped by the compiler: two
   answers with no hash would otherwise be one key.
4. **An identity is always made.** `content_hash` and `canonical_json` are
   what they were in both builds. A pack of another sky is refused in a build
   without the switch exactly as in one with it, and a caller who asks for a
   hash gets one, at the cost of the types it is asked for.
5. **What rests on a stamp says so.** A sidecar names its chart by the
   answer's hash, so cutting one is `UNSUPPORTED`; a calendar feed leaves the
   answer's hash out of its text; and a study is registered by the hash of
   its request, so the `research` family turns `documents` on.
6. **The choice stays the consumer's.** Cargo unifies features, so every
   crate of the SDK takes `teistro-core` without its defaults, and an engine's
   adapter must do the same.

No answer changes with the switch: only the hashes in its provenance.

`NOT_MADE` is 32 zero bytes rather than the hash of nothing that
`Provenance::new` begins `content_hash` with. The hash of nothing is a real
hash, and an answer once carried it by mistake (see `written` in
`envelope.rs`).

## Less code per type, in every build

The third request holds whether or not the switch is used, and is done
first. A member of an object costs its own value's call and two shared ones;
the refusal the writer hands on is one pointer wide; and the reader's checks
that a container was read whole, and its record of where a read failed, are
one copy each.

## How it is held

- `tests/left_out_documents.rs`, run by fast-check in a build without the
  switch: a request's `from_json` is refused naming `documents`; an almanac
  day still answers, its two hashes not made and its settings' hash made; and
  a pack of another sky is still refused.
- `a-stamp-is-stamped`, a lint: a hash put in a provenance is made by
  `stamp`, so a new answer cannot link its type's writer again.
- `documents-are-the-consumer-s`, a lint: no crate or adapter takes
  `teistro-core` with its defaults.
- The size is the consumer's to measure, on its own package. What this
  repository records is its own modules, which always have the switch.

## What stays open

- Measure both parts in the consumer's package once rc.19 is tagged. Until
  then the table above is the only figure, and it is of rc.17.
