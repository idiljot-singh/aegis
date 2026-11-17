//! Property tests (A13): determinism, order independence, monotonicity, stored-input round trip.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use aegis_engine::{
    AssetGraphInput, Bundle, ControlStates, assess, bundled, bundled_files, canonical_json,
    offline_graph, parse_offline_file, sha256_hex, validate_bundle, validate_graph,
};

const CASES: &[&str] = &[
    include_str!("golden/ra-1-support-inbox/input.yaml"),
    include_str!("golden/ra-2-coding-agent/input.yaml"),
    include_str!("golden/ra-3-research-summariser/input.yaml"),
    include_str!("golden/ra-4-payments-ops/input.yaml"),
    include_str!("golden/ra-5-public-chatbot/input.yaml"),
];

fn graphs() -> Vec<AssetGraphInput> {
    let mut out = Vec::new();
    for c in CASES {
        let f = parse_offline_file(c.as_bytes()).expect("parse");
        for a in &f.assets {
            out.push(offline_graph(&f, &a.id).expect("graph"));
        }
    }
    out
}

fn run(g: &AssetGraphInput, bundle: &Bundle) -> Vec<u8> {
    let atlas = aegis_data::pinned().expect("atlas");
    let v = validate_graph(g.clone(), &bundle.vocabulary).expect("valid");
    canonical_json(&assess(&v, bundle, atlas, &ControlStates::new()))
}

#[test]
fn same_input_same_bytes() {
    let b = bundled().expect("bundle");
    for g in graphs() {
        assert_eq!(run(&g, b), run(&g, b));
    }
}

#[test]
fn input_order_never_matters() {
    let b = bundled().expect("bundle");
    for g in graphs() {
        let base = run(&g, b);
        for k in 0..3 {
            let mut x = g.clone();
            match k {
                0 => {
                    x.assets.reverse();
                    x.links.reverse();
                }
                _ => {
                    let n = x.assets.len();
                    x.assets.rotate_left(k % n.max(1));
                    let m = x.links.len();
                    x.links.rotate_left(k % m.max(1));
                }
            }
            for a in &mut x.assets {
                for v in a.attributes.values_mut() {
                    if let Some(arr) = v.value.as_array_mut() {
                        arr.reverse();
                    }
                }
            }
            assert_eq!(run(&x, b), base);
        }
    }
}

#[test]
fn mapping_file_order_never_matters() {
    let atlas = aegis_data::pinned().expect("atlas");
    let idc = aegis_data::pinned_id_changes().expect("idc");
    let mut fs = bundled_files();
    fs.reverse();
    let other = validate_bundle(&fs, atlas, idc).expect("valid");
    let b = bundled().expect("bundle");
    for g in graphs() {
        assert_eq!(run(&g, b), run(&g, &other));
    }
}

#[test]
fn removing_a_rule_only_removes_its_findings() {
    let b = bundled().expect("bundle");
    let atlas = aegis_data::pinned().expect("atlas");
    for g in graphs() {
        let v = validate_graph(g.clone(), &b.vocabulary).expect("valid");
        let full = assess(&v, b, atlas, &ControlStates::new());
        for r in b.rules.rules() {
            let smaller = Bundle {
                rules: b.rules.without_rule(&r.id),
                ..b.clone()
            };
            let less = assess(&v, &smaller, atlas, &ControlStates::new());
            let expected: Vec<_> = full.findings.iter().filter(|f| f.rule_id != r.id).collect();
            let got: Vec<_> = less.findings.iter().collect();
            assert_eq!(got, expected, "removing {}", r.id);
        }
    }
}

#[test]
fn stored_input_round_trip_reproduces_output_hash() {
    let b = bundled().expect("bundle");
    for g in graphs() {
        let v = validate_graph(g, &b.vocabulary).expect("valid");
        let stored = canonical_json(v.input());
        let back: AssetGraphInput = serde_json::from_slice(&stored).expect("json");
        assert_eq!(canonical_json(&back), stored);
        let first = sha256_hex(&run(v.input(), b));
        assert_eq!(sha256_hex(&run(&back, b)), first);
    }
}
