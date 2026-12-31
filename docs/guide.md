# nmea-hdg guide

## Why the checksum comes first

NMEA 0183 sentences are text. A flipped bit can turn a heading into a different heading and still look like a sentence. The checksum is an XOR, so it catches any single-bit change in the payload. `nmea-hdg` refuses the sentence before field parsing when the checksum fails. That refusal is the whole output: `Lifted::Rejected`, with no facts.

`nmea-lift` uses the same checksum rule for GGA, DPT, DBT, and RMC. `nmea-course` uses it for VTG, HDT, and GLL. `nmea-mwv` uses it for MWV. This crate lifts HDG. The four crates stay separate.

## Field layout

The address is five characters: two talker characters and a three-character sentence id.

`HDG` fields used here:

| Index | Field |
|---|---|
| 0 | magnetic heading, degrees |
| 1 | magnetic deviation, degrees, optional |
| 2 | deviation hemisphere `E` or `W` when field 1 is present |
| 3 | magnetic variation, degrees, optional |
| 4 | variation hemisphere `E` or `W` when field 3 is present |

Field 0 is required. An empty heading is malformed. Heading `123.4` is stored as `1234` tenths of a degree in `heading_mag_e1deg`.

An empty field 1 and an empty field 2 emit no `deviation_e1deg` fact and no `deviation_hemi` fact. An empty field 3 and an empty field 4 emit no `variation_e1deg` fact and no `variation_hemi` fact. A missing variation is not zero. A present `0.0` variation is stored as `0`.

When field 1 is present, field 2 must be `E` or `W`. When field 3 is present, field 4 must be `E` or `W`. `E` is east. `W` is west. Letter `N` as a hemisphere is malformed. A hemisphere with an empty magnitude is malformed. A magnitude with an empty hemisphere is malformed.

Deviation and variation stay separate from heading. This crate does not add variation to heading. This crate does not emit `heading_e1deg`. That predicate is HDT true heading in `nmea-course`.

## Integer units

Tenths of a degree keep a one-decimal heading, deviation, or variation exact:

```text
123.4 degrees = 1234 tenths
1.2 degrees = 12 tenths
2.3 degrees = 23 tenths
045.0 degrees = 450 tenths
```

A missing fraction means zeros. A second fractional digit is rejected. Heading stops at 360.0 degrees, the same cap `nmea-lift` uses for RMC course. Deviation and variation stop at 180.0 degrees.

The stored integers are not converted through `f64`. This crate does not convert tenths of a degree into degrees, radians, or any other unit.

## Worked rejection

```text
$HCHDG,123.4,1.2,E,2.3,W*00
```

The payload `HCHDG,123.4,1.2,E,2.3,W` has checksum `56`. The lifter returns `BadChecksum { expected: 0x56, found: 0x00 }` and emits no `heading_mag_e1deg` fact. A later query for that heading must fail because the fact was never written.

```text
$HEHDT,274.0,T*2E
```

HDT is true heading. This crate returns `UnknownSentence("HDT")` and emits no facts.

## Composing with nmea-lift, nmea-course, nmea-mwv, and closed-kb

1. Frame or split the log into lines.
2. Pass GGA, DPT, DBT, and RMC lines to `nmea-lift`.
3. Pass VTG, HDT, and GLL lines to `nmea-course`.
4. Pass MWV lines to `nmea-mwv`.
5. Pass HDG lines to `nmea-hdg`.
6. Concatenate `facts_as_lines` for every accepted sentence.
7. Query `closed-kb`. A missing variation is a query gap, not a lift success.

An HDG line given to `nmea-course` is `UnknownSentence`. An HDT line given to `nmea-hdg` is `UnknownSentence`. The caller chooses the crate from the sentence id. Keep `heading_mag_e1deg` separate from any HDT `heading_e1deg` fact.

The lifter and the query engine stay separate so a checksum failure cannot be mistaken for a failed rule.

## What a successful lift does not prove

A good checksum does not prove the compass. HDG is not true heading. A missing variation is not zero. This crate does not convert units.
