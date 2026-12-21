// OD-03 spike: UTF-16-view string helpers on Rust String backing.
// Measures allocation behavior honestly: iterator-based helpers allocate
// nothing; collecting helpers allocate one Vec<u16> per call (counted).
use std::time::Instant;

fn utf16_len(s: &str) -> usize { s.encode_utf16().count() } // no allocation
fn char_at_utf16(s: &str, idx: usize) -> Option<u16> { s.encode_utf16().nth(idx) } // no allocation

// Collecting substring by UTF-16 indices. Allocates one Vec<u16> per call.
// Returns Err (the documented surrogate-split limitation) if the slice
// would split a surrogate pair or contain unpaired surrogates.
fn substring_utf16(s: &str, start: usize, end: usize, allocs: &mut u64, alloc_bytes: &mut u64) -> Result<String, String> {
    let units: Vec<u16> = s.encode_utf16().collect();
    *allocs += 1;
    *alloc_bytes += (units.len() * 2) as u64;
    if end > units.len() || start > end { return Err("out of range".into()); }
    String::from_utf16(&units[start..end]).map_err(|e| format!("unpaired surrogate: {e}"))
}

fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] }

fn main() {
    let samples = ["Hello", "a\u{1F600}b", "plain ascii text for measurement"];
    for s in samples {
        println!("sample={s:?} utf16_len={} char_count={} char_at1={:?}",
            utf16_len(s), s.chars().count(), char_at_utf16(s, 1));
    }
    // surrogate-split case: emoji at units 1..3; substring(1,2) splits pair.
    let mut a = 0u64; let mut b = 0u64;
    println!("split_case={:?}", substring_utf16("a\u{1F600}b", 1, 2, &mut a, &mut b));
    println!("whole_pair={:?}", substring_utf16("a\u{1F600}b", 1, 3, &mut a, &mut b));
    println!("collecting_helper_allocs={a} alloc_bytes_cumulative={b}");

    let long = "x".repeat(10_000);
    for (name, f) in [("utf16_len_iter", 0), ("substring_collect", 1)] {
        let mut times = Vec::new();
        for _ in 0..5 {
            let t = Instant::now();
            let mut acc = 0usize;
            for _ in 0..1000 {
                if f == 0 { acc += utf16_len(&long); } else {
                    let mut a2 = 0u64; let mut b2 = 0u64;
                    acc += substring_utf16(&long, 10, 20, &mut a2, &mut b2).unwrap().len();
                }
            }
            times.push(t.elapsed().as_nanos() as f64 / 1000.0);
            std::hint::black_box(acc);
        }
        println!("{name}: median_us_per_1000={:.2} runs_us={times:?}", median(times.clone()));
    }
    println!("OD03_CONCLUSION backing=UTF8_String_plus_utf16_view; surrogate_split=Err_documented_limitation");
}
