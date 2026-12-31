# nmea-hdg

`nmea-hdg` turns NMEA 0183 HDG sentences into ground facts. A fact is a predicate, integer or atom arguments, a source id, and the original sentence. The crate checks the checksum before it emits anything. A rejected sentence produces no facts.

This is a lifter. It does not open a serial port, answer queries, or store facts in a database. `nmea-lift` stays the crate for GGA, DPT, DBT, and RMC. `nmea-course` stays the crate for VTG, HDT, and GLL. `nmea-mwv` stays the crate for MWV.

HDG is magnetic heading. It is not true heading. Optional deviation and variation stay separate facts. This crate does not add variation to heading.

## Install

```sh
cargo add nmea-hdg
```

Library name: `nmea_hdg`.

## Level 1 — lift one sentence

```rust
use nmea_hdg::{lift_sentence, Lifted};

let line = "$HCHDG,123.4,1.2,E,2.3,W*56";
match lift_sentence("nmea1", line) {
    Lifted::Facts(facts) => {
        for fact in facts {
            println!("{} {:?}", fact.pred, fact.args);
        }
    }
    Lifted::Rejected(reason) => println!("rejected: {reason:?}"),
}
```

The checksum is the XOR of every byte between `$` and `*`, written as two hex digits. `*56` is the checksum of that HDG example. Change one payload byte and the sentence is rejected.

## Level 2 — lift a log

`lift_log` reads lines. Empty lines are skipped. Accepted sentences receive ids `nmea1`, `nmea2`, and so on, in acceptance order. A rejected line keeps its 1-based line number and does not consume an id.

```rust
use nmea_hdg::{lift_log, Lifted};

let log = "$HCHDG,123.4,1.2,E,2.3,W*56\n$HCHDG,123.4,1.2,E,2.3,W*00\n";
for (line_no, lifted) in lift_log(log) {
    match lifted {
        Lifted::Facts(facts) => println!("line {line_no}: {} facts", facts.len()),
        Lifted::Rejected(reason) => println!("line {line_no}: {reason:?}"),
    }
}
```

## Level 3 — hand facts to a query engine

`facts_as_lines` writes each fact as a clause that `closed-kb` can parse:

```text
sentence('nmea1', 'hdg', 'HC').
heading_mag_e1deg('nmea1', 1234).
deviation_e1deg('nmea1', 12).
deviation_hemi('nmea1', 'E').
variation_e1deg('nmea1', 23).
variation_hemi('nmea1', 'W').
lifted_from('nmea1', '$HCHDG,123.4,1.2,E,2.3,W*56').
```

Atoms are single-quoted. A quote inside an atom is doubled. Integers stay integers. The query engine is a separate crate. This crate only produces the text.

## What each sentence becomes

| Sentence | Facts | Units |
|---|---|---|
| `HDG` | `sentence`, `heading_mag_e1deg`, `lifted_from`, and `deviation_e1deg` with `deviation_hemi`, and `variation_e1deg` with `variation_hemi`, when those fields are present | tenths of a degree; hemisphere atoms `E` or `W` |

Magnetic heading `123.4` degrees is `1234` tenths of a degree. Deviation `1.2` degrees is `12` tenths. Variation `2.3` degrees is `23` tenths. The stored integers are parsed from decimal digits. They are not converted through `f64`. This crate does not convert tenths of a degree into another unit.

Magnetic heading is required. An empty heading field is malformed. An empty deviation magnitude and an empty deviation hemisphere emit no `deviation_e1deg` fact and no `deviation_hemi` fact. An empty variation magnitude and an empty variation hemisphere emit no `variation_e1deg` fact and no `variation_hemi` fact. A missing variation is not stored as zero.

A present deviation or variation magnitude requires hemisphere `E` or `W`. A present hemisphere requires a magnitude. Hemisphere other than `E` or `W` is malformed.

Heading stops at 360.0 degrees. Deviation and variation stop at 180.0 degrees. A second fractional digit is rejected because the stored unit is tenths of a degree.

Any two-letter talker is accepted. The sentence id is the last three characters of the five-character address, so `HCHDG` and `IIHDG` both work.

## Rejections

| `Reject` | Meaning |
|---|---|
| `MissingDollar` | the line does not start with `$` |
| `MissingChecksum` | there is no `*hh` field |
| `BadChecksum { expected, found }` | the XOR does not match |
| `UnknownSentence` | the id is not `HDG` |
| `Malformed` | a required field is missing, non-numeric, or out of range |

A malformed sentence with a good checksum is still rejected. HDT is `UnknownSentence`. This crate does not lift true heading.

## Level 4 — what a successful lift does not prove

A good checksum shows that the bytes between `$` and `*` match the two hex digits. It does not show that the compass is correct, that the talker is the device you meant, or that a later query interpreted the units correctly. `lifted_from` preserves the sentence so a later check can compare the facts with the source line.

A lifted HDG heading is magnetic heading. It is not true heading. HDT remains the true-heading sentence, and `nmea-course` stores that as `heading_e1deg`. A missing variation is not zero. This crate does not add variation to heading, and it does not convert units.

The battle tests lift one good HDG, reject a bad checksum, reject a missing checksum, reject HDT, reject an unknown sentence, keep ids stable across a rejected line, and check missing optional fields, extra fractional digits, the heading cap, hemispheres, and lowercase checksum digits.

## For agents

1. Call `lift_sentence` or `lift_log`. Do not invent facts for a `Rejected` result.
2. Keep `source_id` and `sentence` with every fact you forward.
3. Treat units as integers. Do not convert `heading_mag_e1deg`, `deviation_e1deg`, or `variation_e1deg` through floating point if a later check needs the same integer.
4. Pass `facts_as_lines` to a query engine only after you have dropped rejected lines.
5. Read [docs/guide.md](docs/guide.md) for the field layout and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
