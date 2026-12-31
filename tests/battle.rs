use nmea_hdg::{facts_as_lines, lift_log, lift_sentence, xor_checksum, Arg, Lifted, Reject};

fn sentence(payload: &str) -> String {
    format!("${payload}*{:02X}", xor_checksum(payload))
}

fn int_pred(facts: &[nmea_hdg::Fact], pred: &str) -> i64 {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Int(value)) => *value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn atom_pred<'a>(facts: &'a [nmea_hdg::Fact], pred: &str) -> &'a str {
    match facts.iter().find(|f| f.pred == pred).map(|f| &f.args[1]) {
        Some(Arg::Atom(value)) => value,
        other => panic!("{pred}: {other:?}"),
    }
}

fn assert_source(facts: &[nmea_hdg::Fact], source_id: &str, line: &str) {
    assert!(facts
        .iter()
        .all(|f| f.source_id == source_id && f.sentence == line));
}

fn assert_malformed_no_facts(line: &str) {
    match lift_sentence("nmea1", line) {
        Lifted::Rejected(Reject::Malformed(_)) => {}
        other => panic!("expected Malformed for {line}, got {other:?}"),
    }
}

fn assert_no_pred(facts: &[nmea_hdg::Fact], pred: &str) {
    assert!(facts.iter().all(|f| f.pred != pred), "unexpected {pred}");
}

#[test]
fn good_hdg_stores_magnetic_heading_deviation_and_variation() {
    let line = sentence("HCHDG,123.4,1.2,E,2.3,W");
    assert_eq!(line, "$HCHDG,123.4,1.2,E,2.3,W*56");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(atom_pred(&facts, "sentence"), "hdg");
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 1234);
            assert_eq!(int_pred(&facts, "deviation_e1deg"), 12);
            assert_eq!(atom_pred(&facts, "deviation_hemi"), "E");
            assert_eq!(int_pred(&facts, "variation_e1deg"), 23);
            assert_eq!(atom_pred(&facts, "variation_hemi"), "W");
            assert_no_pred(&facts, "heading_e1deg");
            assert_source(&facts, "nmea1", &line);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_variation_emits_no_variation_fact() {
    let line = sentence("HCHDG,123.4,1.2,E,,");
    assert_eq!(line, "$HCHDG,123.4,1.2,E,,*2E");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 1234);
            assert_eq!(int_pred(&facts, "deviation_e1deg"), 12);
            assert_eq!(atom_pred(&facts, "deviation_hemi"), "E");
            assert_no_pred(&facts, "variation_e1deg");
            assert_no_pred(&facts, "variation_hemi");
            assert_source(&facts, "nmea1", &line);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_deviation_emits_no_deviation_fact() {
    let line = sentence("HCHDG,123.4,,,2.3,W");
    assert_eq!(line, "$HCHDG,123.4,,,2.3,W*3E");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 1234);
            assert_no_pred(&facts, "deviation_e1deg");
            assert_no_pred(&facts, "deviation_hemi");
            assert_eq!(int_pred(&facts, "variation_e1deg"), 23);
            assert_eq!(atom_pred(&facts, "variation_hemi"), "W");
            assert_source(&facts, "nmea1", &line);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_optional_fields_emit_heading_only() {
    let line = sentence("HCHDG,123.4");
    assert_eq!(line, "$HCHDG,123.4*46");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 1234);
            assert_no_pred(&facts, "deviation_e1deg");
            assert_no_pred(&facts, "deviation_hemi");
            assert_no_pred(&facts, "variation_e1deg");
            assert_no_pred(&facts, "variation_hemi");
            assert_source(&facts, "nmea1", &line);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn present_zero_variation_is_stored_as_zero() {
    let line = sentence("HCHDG,360.0,0.0,E,0.0,W");
    assert_eq!(line, "$HCHDG,360.0,0.0,E,0.0,W*55");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 3600);
            assert_eq!(int_pred(&facts, "deviation_e1deg"), 0);
            assert_eq!(int_pred(&facts, "variation_e1deg"), 0);
            assert_eq!(atom_pred(&facts, "variation_hemi"), "W");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_checksum_emits_no_facts() {
    match lift_sentence("nmea1", "$HCHDG,123.4,1.2,E,2.3,W*00") {
        Lifted::Rejected(Reject::BadChecksum { expected, found }) => {
            assert_eq!(expected, 0x56);
            assert_eq!(found, 0x00);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_checksum_emits_no_facts() {
    match lift_sentence("nmea1", "$HCHDG,123.4,1.2,E,2.3,W") {
        Lifted::Rejected(Reject::MissingChecksum) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn hdt_is_unknown_sentence() {
    match lift_sentence("nmea1", "$HEHDT,274.0,T*2E") {
        Lifted::Rejected(Reject::UnknownSentence(id)) => assert_eq!(id, "HDT"),
        other => panic!("{other:?}"),
    }
    match lift_sentence("nmea1", &sentence("HEHDT,274.0,T")) {
        Lifted::Rejected(Reject::UnknownSentence(id)) => assert_eq!(id, "HDT"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn unknown_sentence_is_rejected() {
    match lift_sentence(
        "nmea1",
        "$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47",
    ) {
        Lifted::Rejected(Reject::UnknownSentence(id)) => assert_eq!(id, "GGA"),
        other => panic!("{other:?}"),
    }
    match lift_sentence(
        "nmea1",
        &sentence("GPVTG,054.7,T,034.4,M,005.5,N,010.2,K,A"),
    ) {
        Lifted::Rejected(Reject::UnknownSentence(id)) => assert_eq!(id, "VTG"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn missing_heading_is_rejected() {
    assert_malformed_no_facts(&sentence("HCHDG,,1.2,E,2.3,W"));
}

#[test]
fn extra_fractional_digits_are_rejected() {
    assert_malformed_no_facts(&sentence("HCHDG,123.45,1.2,E,2.3,W"));
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.23,E,2.3,W"));
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.2,E,2.34,W"));
}

#[test]
fn heading_past_360_is_rejected() {
    assert_malformed_no_facts(&sentence("HCHDG,360.1,1.2,E,2.3,W"));
}

#[test]
fn hemisphere_must_be_e_or_w() {
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.2,N,2.3,W"));
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.2,E,2.3,S"));
}

#[test]
fn incomplete_optional_pair_is_rejected() {
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.2,,2.3,W"));
    assert_malformed_no_facts(&sentence("HCHDG,123.4,,E,2.3,W"));
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.2,E,2.3,"));
    assert_malformed_no_facts(&sentence("HCHDG,123.4,1.2,E,,W"));
}

#[test]
fn talker_may_vary() {
    let line = sentence("IIHDG,045.0,2.0,W,14.0,E");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            let sentence_fact = facts.iter().find(|f| f.pred == "sentence").unwrap();
            assert_eq!(sentence_fact.args[2], Arg::Atom("II".into()));
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 450);
            assert_eq!(atom_pred(&facts, "deviation_hemi"), "W");
            assert_eq!(int_pred(&facts, "variation_e1deg"), 140);
            assert_eq!(atom_pred(&facts, "variation_hemi"), "E");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn facts_as_lines_quotes_atoms() {
    let line = sentence("HCHDG,123.4,1.2,E,2.3,W");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            let text = facts_as_lines(&facts);
            assert!(text.contains("sentence('nmea1', 'hdg', 'HC')."));
            assert!(text.contains("heading_mag_e1deg('nmea1', 1234)."));
            assert!(text.contains("deviation_e1deg('nmea1', 12)."));
            assert!(text.contains("deviation_hemi('nmea1', 'E')."));
            assert!(text.contains("variation_e1deg('nmea1', 23)."));
            assert!(text.contains("variation_hemi('nmea1', 'W')."));
            assert!(text.contains(&format!("lifted_from('nmea1', '{line}').")));
            assert!(!text.contains("heading_e1deg"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn rejected_lines_do_not_consume_ids() {
    let log = format!(
        "{}\n{}\n{}\n",
        sentence("HCHDG,123.4,1.2,E,2.3,W"),
        "$HCHDG,123.4,1.2,E,2.3,W*00",
        sentence("HCHDG,123.4,1.2,E,,")
    );
    let lifted = lift_log(&log);
    let ids: Vec<_> = lifted
        .iter()
        .filter_map(|(_, item)| match item {
            Lifted::Facts(facts) => Some(facts[0].source_id.clone()),
            Lifted::Rejected(_) => None,
        })
        .collect();
    assert_eq!(ids, vec!["nmea1", "nmea2"]);
}

#[test]
fn lowercase_checksum_is_accepted() {
    let payload = "HCHDG,123.4,1.2,E,2.3,W";
    let line = format!("${payload}*{:02x}", xor_checksum(payload));
    assert!(matches!(lift_sentence("nmea1", &line), Lifted::Facts(_)));
}

#[test]
fn every_single_bit_checksum_flip_is_rejected() {
    let good = sentence("HCHDG,123.4,1.2,E,2.3,W");
    let Lifted::Facts(_) = lift_sentence("nmea1", &good) else {
        panic!("fixture");
    };
    let (payload, _) = good[1..].split_once('*').unwrap();
    for bit in 0..8 {
        let bad = format!("${payload}*{:02X}", xor_checksum(payload) ^ (1 << bit));
        match lift_sentence("nmea1", &bad) {
            Lifted::Rejected(Reject::BadChecksum { .. }) => {}
            other => panic!("bit {bit}: {other:?}"),
        }
    }
}

#[test]
fn variation_is_not_added_to_heading() {
    let line = sentence("HCHDG,123.4,1.2,E,2.3,W");
    match lift_sentence("nmea1", &line) {
        Lifted::Facts(facts) => {
            assert_eq!(int_pred(&facts, "heading_mag_e1deg"), 1234);
            assert_ne!(int_pred(&facts, "heading_mag_e1deg"), 1234 - 23);
            assert_ne!(int_pred(&facts, "heading_mag_e1deg"), 1234 + 23);
        }
        other => panic!("{other:?}"),
    }
}
