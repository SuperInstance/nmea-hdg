# nmea-hdg agent contract

## Call

- `lift_sentence(source_id, line) -> Lifted`
- `lift_log(text) -> Vec<(line_number, Lifted)>`
- `facts_as_lines(facts) -> String`
- `xor_checksum(payload) -> u8` where `payload` excludes `$` and `*hh`
- `HDG_HEMI_LETTERS` is `EW`

## Success

`Lifted::Facts` is a non-empty vector. Every fact has the same `source_id` and the same original `sentence`. Predicates are only `sentence`, `heading_mag_e1deg`, `deviation_e1deg`, `deviation_hemi`, `variation_e1deg`, `variation_hemi`, and `lifted_from`.

Exact predicate names:

| Predicate | Arguments | When emitted |
|---|---|---|
| `sentence` | `source_id`, `'hdg'`, talker | every accepted HDG |
| `heading_mag_e1deg` | `source_id`, integer tenths | every accepted HDG |
| `deviation_e1deg` | `source_id`, integer tenths | deviation magnitude present |
| `deviation_hemi` | `source_id`, `'E'` or `'W'` | deviation magnitude present |
| `variation_e1deg` | `source_id`, integer tenths | variation magnitude present |
| `variation_hemi` | `source_id`, `'E'` or `'W'` | variation magnitude present |
| `lifted_from` | `source_id`, original sentence | every accepted HDG |

## Failure

`Lifted::Rejected` means emit nothing for that line. Record the line number and the `Reject` value. Do not retry by stripping the checksum.

## Invariants

- A rejected line does not consume a `nmeaN` id.
- Integers are the stored values. Do not round-trip them through `f64` before a later equality check.
- `facts_as_lines` quotes every atom.
- Magnetic heading is tenths of a degree. Deviation and variation are tenths of a degree.
- Heading, deviation, and variation extra fractional digits are `Malformed`.
- Magnetic heading is required. An empty heading is `Malformed`.
- An empty deviation pair emits no `deviation_e1deg` fact and no `deviation_hemi` fact.
- An empty variation pair emits no `variation_e1deg` fact and no `variation_hemi` fact. A missing variation is not zero.
- A present deviation or variation magnitude requires hemisphere `E` or `W`.
- Heading stops at 360.0 degrees. Deviation and variation stop at 180.0 degrees.
- This crate does not add variation to heading.
- Unknown sentence ids, including `HDT`, `GGA`, `DPT`, `DBT`, `RMC`, `VTG`, `GLL`, and `MWV`, are `UnknownSentence`.

## Out of scope

Serial I/O, framing, GGA, DPT, DBT, RMC, VTG, HDT, GLL, MWV, AIS, Quilt storage, query answering, adding variation to heading, converting magnetic heading into true heading, unit conversion, and endpoint generation. Those jobs belong to the caller or to `nmea-lift`, `nmea-course`, `nmea-mwv`, and `nmea-lines`.

## does-not-prove

A successful lift does not prove that HDG is true heading. A missing variation is not zero. A good checksum does not prove the compass. This crate does not convert units.
