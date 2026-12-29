//! java_compat runtime: Java-semantics helpers for generated projects.
//! Real workspace crate; rust_codegen vendors these sources (see
//! GATE-0_PROSPECTIVE_BASELINE disposal / compat spec §2 as revised).

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

pub type JavaChar = u16;

// ---------- arrays / collections ----------
#[derive(Clone, Debug)]
pub struct JavaArray<T> { pub v: Vec<T> }
impl<T> JavaArray<T> {
    pub fn new(v: Vec<T>) -> Self { Self { v } }
    pub fn len(&self) -> i32 { self.v.len() as i32 }
    pub fn get(&self, i: i32) -> &T { &self.v[i as usize] }
    pub fn set(&mut self, i: i32, val: T) { self.v[i as usize] = val; }
}
impl<T: Clone> JavaArray<T> {
    pub fn clone_array(&self) -> Self { Self { v: self.v.clone() } }
}

#[derive(Clone, Debug, Default)]
pub struct JavaArrayList<T> { pub v: Vec<T> }
impl<T> JavaArrayList<T> {
    pub fn new() -> Self { Self { v: Vec::new() } }
    pub fn with_capacity(_c: usize) -> Self { Self::new() }
    pub fn add(&mut self, x: T) -> bool { self.v.push(x); true }
    pub fn size(&self) -> i32 { self.v.len() as i32 }
    pub fn is_empty(&self) -> bool { self.v.is_empty() }
    pub fn clear(&mut self) { self.v.clear(); }
    pub fn iterator(&self) -> Vec<T> where T: Clone { self.v.clone() }
}
impl<T: Clone> JavaArrayList<T> {
    pub fn get(&self, i: i32) -> T { self.v[i as usize].clone() }
    pub fn set(&mut self, i: i32, x: T) -> T { let old = self.v[i as usize].clone(); self.v[i as usize] = x; old }
    pub fn contains(&self, x: &T) -> bool where T: PartialEq { self.v.iter().any(|e| e == x) }
    pub fn index_of(&self, x: &T) -> i32 where T: PartialEq { self.v.iter().position(|e| e == x).map(|p| p as i32).unwrap_or(-1) }
    pub fn last_index_of(&self, x: &T) -> i32 where T: PartialEq { self.v.iter().rposition(|e| e == x).map(|p| p as i32).unwrap_or(-1) }
    pub fn remove_at(&mut self, i: i32) -> T { self.v.remove(i as usize) }
    pub fn remove_obj(&mut self, x: &T) -> bool where T: PartialEq {
        if let Some(p) = self.v.iter().position(|e| e == x) { self.v.remove(p); true } else { false }
    }
    pub fn add_at(&mut self, i: i32, x: T) { self.v.insert(i as usize, x); }
    pub fn to_vec(&self) -> Vec<T> { self.v.clone() }
}

#[derive(Clone, Debug, Default)]
pub struct JavaHashMap<K, V> { pub m: HashMap<K, V> }
impl<K: Eq + Hash + Clone, V: Clone> JavaHashMap<K, V> {
    pub fn new() -> Self { Self { m: HashMap::new() } }
    pub fn put(&mut self, k: K, v: V) -> Option<V> { self.m.insert(k, v) }
    pub fn get(&self, k: &K) -> Option<V> { self.m.get(k).cloned() }
    pub fn contains_key(&self, k: &K) -> bool { self.m.contains_key(k) }
    pub fn contains_value(&self, v: &V) -> bool where V: PartialEq { self.m.values().any(|x| x == v) }
    pub fn remove(&mut self, k: &K) -> Option<V> { self.m.remove(k) }
    pub fn size(&self) -> i32 { self.m.len() as i32 }
    pub fn is_empty(&self) -> bool { self.m.is_empty() }
    pub fn clear(&mut self) { self.m.clear(); }
    pub fn keys(&self) -> Vec<K> { self.m.keys().cloned().collect() }
    pub fn values(&self) -> Vec<V> { self.m.values().cloned().collect() }
    pub fn entries(&self) -> Vec<(K, V)> { self.m.iter().map(|(k, v)| (k.clone(), v.clone())).collect() }
}

#[derive(Clone, Debug, Default)]
pub struct JavaHashSet<T> { pub s: HashSet<T> }
impl<T: Eq + Hash + Clone> JavaHashSet<T> {
    pub fn new() -> Self { Self { s: HashSet::new() } }
    pub fn add(&mut self, x: T) -> bool { self.s.insert(x) }
    pub fn contains(&self, x: &T) -> bool { self.s.contains(x) }
    pub fn remove(&mut self, x: &T) -> bool { self.s.remove(x) }
    pub fn size(&self) -> i32 { self.s.len() as i32 }
    pub fn is_empty(&self) -> bool { self.s.is_empty() }
    pub fn clear(&mut self) { self.s.clear(); }
    pub fn iterator(&self) -> Vec<T> { self.s.iter().cloned().collect() }
}

// ---------- strings (UTF-16 view semantics, OD-03) ----------
pub fn utf16_len(s: &str) -> i32 { s.encode_utf16().count() as i32 }
pub fn char_at_utf16(s: &str, i: i32) -> u16 { s.encode_utf16().nth(i as usize).unwrap_or(0) }
pub fn substring_utf16(s: &str, start: i32, end: i32) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    match String::from_utf16(&units[start as usize..end as usize]) {
        Ok(v) => v,
        Err(e) => panic!("java.lang.StringIndexOutOfBounds/surrogate-split unsupported: {e}"),
    }
}
pub fn substring_from(s: &str, start: i32) -> String { substring_utf16(s, start, utf16_len(s)) }
pub fn java_string_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for u in s.encode_utf16() { h = h.wrapping_mul(31).wrapping_add(u as i32); }
    h
}
pub fn string_equals(a: &str, b: &str) -> bool { a == b }
/// Java `==` value comparison where one side may be a null String
/// (e.g. `Throwable.getMessage()`): null equals no String value.
pub fn nullable_string_equals(a: &Option<String>, b: &str) -> bool { a.as_deref() == Some(b) }
pub fn string_compare(a: &str, b: &str) -> i32 {
    let mut ai = a.encode_utf16(); let mut bi = b.encode_utf16();
    loop {
        match (ai.next(), bi.next()) {
            (None, None) => return 0,
            (None, Some(_)) => return -1,
            (Some(_), None) => return 1,
            (Some(x), Some(y)) => if x != y { return x as i32 - y as i32; },
        }
    }
}
pub fn string_index_of(s: &str, needle: &str, from_utf16: i32) -> i32 {
    // byte-search then convert byte index to UTF-16 index (search is ASCII-safe for our corpus; non-ASCII handled by char counting)
    let from_bytes = s.char_indices().nth(from_utf16.max(0) as usize).map(|(i, _)| i).unwrap_or(s.len());
    if from_bytes >= s.len() && !needle.is_empty() { return -1; }
    match s[from_bytes.min(s.len())..].find(needle) {
        Some(rel) => s[..from_bytes + rel].encode_utf16().count() as i32,
        None => -1,
    }
}
pub fn string_contains(s: &str, needle: &str) -> bool { needle.is_empty() || s.contains(needle) }
pub fn string_trim(s: &str) -> String { s.trim_matches(|c: char| (c as u32) <= (' ' as u32)).to_string() }
pub fn string_replace(s: &str, from: &str, to: &str) -> String { s.replace(from, to) }
pub fn string_replace_char(s: &str, from: u16, to: u16) -> String {
    let fc = char::from_u32(from as u32).unwrap_or('\u{fffd}');
    let tc = char::from_u32(to as u32).unwrap_or('\u{fffd}');
    s.replace(fc, tc.to_string().as_str())
}
pub fn string_join(delim: &str, parts: &[String]) -> String { parts.join(delim) }
pub fn value_of_int(v: i32) -> String { v.to_string() }
pub fn value_of_long(v: i64) -> String { v.to_string() }
pub fn value_of_double(v: f64) -> String { java_double_to_string(v) }
pub fn value_of_bool(v: bool) -> String { if v { "true".into() } else { "false".into() } }
pub fn value_of_obj(s: &str) -> String { s.to_string() }
pub fn java_double_to_string(v: f64) -> String {
    if v.is_nan() { return "NaN".into(); }
    if v.is_infinite() { return if v > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    let s = format!("{v}");
    if !s.contains('.') && !s.contains('e') && !s.contains('E') { format!("{s}.0") } else { s }
}

#[derive(Clone, Debug, Default)]
pub struct JavaStringBuilder { pub s: String }
impl JavaStringBuilder {
    pub fn new() -> Self { Self { s: String::new() } }
    pub fn with_str(x: &str) -> Self { Self { s: x.to_string() } }
    pub fn length(&self) -> i32 { utf16_len(&self.s) }
    pub fn capacity(&self) -> i32 { self.s.capacity() as i32 }
    pub fn append_str(&mut self, x: &str) -> &mut Self { self.s.push_str(x); self }
    pub fn append_builder(&mut self, x: &JavaStringBuilder) -> &mut Self { self.s.push_str(&x.s.clone()); self }
    pub fn append_char_array(&mut self, x: &[u16]) -> &mut Self { for u in x { if let Some(c) = char::from_u32(*u as u32) { self.s.push(c); } } self }
    pub fn append_char(&mut self, x: u16) -> &mut Self { if let Some(c) = char::from_u32(x as u32) { self.s.push(c); } self }
    pub fn append_int(&mut self, x: i32) -> &mut Self { self.s.push_str(&x.to_string()); self }
    pub fn append_long(&mut self, x: i64) -> &mut Self { self.s.push_str(&x.to_string()); self }
    pub fn append_bool(&mut self, x: bool) -> &mut Self { self.s.push_str(&value_of_bool(x)); self }
    pub fn append_double(&mut self, x: f64) -> &mut Self { self.s.push_str(&java_double_to_string(x)); self }
    pub fn append_obj(&mut self, x: &str) -> &mut Self { self.s.push_str(x); self }
    pub fn char_at(&self, i: i32) -> u16 { char_at_utf16(&self.s, i) }
    pub fn set_char_at(&mut self, i: i32, c: u16) {
        let ch = char::from_u32(c as u32).unwrap_or('\u{fffd}');
        let byte_idx = self.s.char_indices().nth(i as usize).map(|(b, _)| b).unwrap_or(self.s.len());
        self.s.replace_range(byte_idx..byte_idx + ch.len_utf8().min(1).max(1).min(self.s.len() - byte_idx.min(self.s.len())), &ch.to_string());
    }
    pub fn substring(&self, i: i32) -> String { substring_from(&self.s, i) }
    pub fn reverse(&mut self) -> &mut Self { self.s = self.s.chars().rev().collect(); self }
    pub fn to_java_string(&self) -> String { self.s.clone() }
    #[allow(non_snake_case)]
    pub fn java_toString(&self) -> String { self.s.clone() }
}

// ---------- math ----------
pub fn math_abs_int(x: i32) -> i32 { x.wrapping_abs() }
pub fn math_abs_long(x: i64) -> i64 { x.wrapping_abs() }
pub fn math_abs_double(x: f64) -> f64 { x.abs() }
pub fn math_abs_float(x: f32) -> f32 { x.abs() }
pub fn math_max_int(a: i32, b: i32) -> i32 { a.max(b) }
pub fn math_max_long(a: i64, b: i64) -> i64 { a.max(b) }
pub fn math_max_double(a: f64, b: f64) -> f64 { a.max(b) }
pub fn math_max_float(a: f32, b: f32) -> f32 { a.max(b) }
pub fn math_min_int(a: i32, b: i32) -> i32 { a.min(b) }
pub fn math_min_long(a: i64, b: i64) -> i64 { a.min(b) }
pub fn math_min_double(a: f64, b: f64) -> f64 { a.min(b) }
pub fn math_min_float(a: f32, b: f32) -> f32 { a.min(b) }
pub fn math_sqrt(x: f64) -> f64 { x.sqrt() }
pub fn math_pow(a: f64, b: f64) -> f64 { a.powf(b) }
pub fn math_floor(x: f64) -> f64 { x.floor() }
pub fn math_ceil(x: f64) -> f64 { x.ceil() }
pub fn math_round_double(x: f64) -> i64 { (x + 0.5).floor() as i64 }
pub fn math_round_float(x: f32) -> i32 { (x + 0.5).floor() as i32 }
pub fn div_int(a: i32, b: i32) -> Result<i32, Box<JavaThrowable>> {
    if b == 0 { return Err(throwable_builtin("java.lang.ArithmeticException", "/ by zero")); }
    Ok(a.wrapping_div(b))
}
pub fn div_long(a: i64, b: i64) -> Result<i64, Box<JavaThrowable>> {
    if b == 0 { return Err(throwable_builtin("java.lang.ArithmeticException", "/ by zero")); }
    Ok(a.wrapping_div(b))
}
pub fn rem_int(a: i32, b: i32) -> Result<i32, Box<JavaThrowable>> {
    if b == 0 { return Err(throwable_builtin("java.lang.ArithmeticException", "/ by zero")); }
    Ok(a.wrapping_rem(b))
}
pub fn rem_long(a: i64, b: i64) -> Result<i64, Box<JavaThrowable>> {
    if b == 0 { return Err(throwable_builtin("java.lang.ArithmeticException", "/ by zero")); }
    Ok(a.wrapping_rem(b))
}

// ---------- java.util.Random (specified LCG replication) ----------
#[derive(Clone, Debug)]
pub struct JavaRandom { seed: u64 }
const MASK48: u64 = (1u64 << 48) - 1;
impl JavaRandom {
    pub fn new_seed(seed: i64) -> Self { Self { seed: (seed as u64 ^ 0x5DEECE66D) & MASK48 } }
    pub fn new() -> Self { Self { seed: 0 } }
    fn next_bits(&mut self, bits: u32) -> u32 {
        self.seed = (self.seed.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & MASK48;
        (self.seed >> (48 - bits)) as u32
    }
    pub fn next_int(&mut self) -> i32 { self.next_bits(32) as i32 }
    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        if bound <= 0 { panic!("java.lang.IllegalArgumentException: bound must be positive"); }
        if (bound as u32).is_power_of_two() {
            return ((bound as u64 * self.next_bits(31) as u64) >> 31) as i32;
        }
        let mut bits; let mut val;
        loop {
            bits = self.next_bits(31); val = (bits % bound as u32) as i32;
            if (bits as i64 - val as i64 + (bound as i64 - 1)) >= 0 { break; }
        }
        val
    }
    pub fn next_long(&mut self) -> i64 { ((self.next_bits(32) as u64) << 32 | self.next_bits(32) as u64) as i64 }
    pub fn next_double(&mut self) -> f64 { (((self.next_bits(26) as u64) << 27) + self.next_bits(27) as u64) as f64 / (1u64 << 53) as f64 }
    pub fn next_boolean(&mut self) -> bool { self.next_bits(1) != 0 }
}

// ---------- wrappers / parsing ----------
pub fn parse_int(s: &str) -> i32 { s.trim().parse::<i32>().unwrap_or_else(|_| panic!("java.lang.NumberFormatException: For input string: \"{s}\"")) }
pub fn parse_long(s: &str) -> i64 { s.trim().parse::<i64>().unwrap_or_else(|_| panic!("java.lang.NumberFormatException: For input string: \"{s}\"")) }
pub fn parse_double(s: &str) -> f64 { s.trim().parse::<f64>().unwrap_or_else(|_| panic!("java.lang.NumberFormatException: For input string: \"{s}\"")) }
pub fn parse_bool(s: &str) -> bool { s.eq_ignore_ascii_case("true") }

// ---------- throwables ----------
#[derive(Clone, Debug)]
pub struct JavaThrowable {
    pub chain: Vec<String>, // type name first, then ancestors up to java.lang.Throwable
    /// Detail message; `None` is Java `null` (no-arg constructors), distinct
    /// from `Some("")` — `Throwable.getMessage()` is nullable in Java.
    pub message: Option<String>,
}
impl JavaThrowable {
    pub fn with_chain(chain: Vec<String>, message: impl Into<String>) -> Self { Self { chain, message: Some(message.into()) } }
    pub fn with_chain_nullable(chain: Vec<String>, message: Option<String>) -> Self { Self { chain, message } }
    pub fn is_a(&self, ancestor: &str) -> bool { self.chain.iter().any(|c| c == ancestor) }
    pub fn type_name(&self) -> &str { self.chain.first().map(|s| s.as_str()).unwrap_or("java.lang.Throwable") }
    pub fn to_java_string(&self) -> String {
        // Java Throwable.toString(): fully-qualified class name
        // (Class.getName()), plus ": " + detail message iff the detail
        // message is non-null (empty string counts).
        let n = self.type_name();
        match &self.message {
            None => n.to_string(),
            Some(m) => format!("{n}: {m}"),
        }
    }
    /// Legacy prefixed accessor preserved for existing callers. `None`
    /// (Java null message) reads as "" here; generated code that must
    /// preserve null uses `java_getMessage_nullable` / `getMessage`.
    #[allow(non_snake_case)]
    pub fn java_getMessage(&self) -> String { self.message.clone().unwrap_or_default() }
    #[allow(non_snake_case)]
    pub fn java_getMessage_nullable(&self) -> Option<String> { self.message.clone() }
    /// Java-facing `Throwable.getMessage()` name with Java's nullable
    /// semantics: `None` is a null detail message. Generated code for a
    /// dynamic receiver calls the unprefixed Java method name
    /// (`__r.getMessage()`); the translator renders `None` as Java's
    /// "null" in string contexts.
    #[allow(non_snake_case)]
    pub fn getMessage(&self) -> Option<String> { self.message.clone() }
    #[allow(non_snake_case)]
    pub fn java_toString(&self) -> String { self.to_java_string() }
    /// Java-facing `Throwable.toString()` name, mirroring `getMessage()`:
    /// dynamic-receiver generated code calls `__r.toString()`.
    #[allow(non_snake_case)]
    pub fn toString(&self) -> String { self.java_toString() }
}

/// Uncaught Java exception: print the JVM-style first line to stderr and
/// exit with code 1. Internal Rust bugs must keep panicking (exit 101) so
/// they stay distinguishable from Java-level exceptions.
pub fn uncaught_throw(e: Box<JavaThrowable>) -> ! {
    match &e.message {
        None => eprintln!("Exception in thread \"main\" {}", e.type_name()),
        Some(m) => eprintln!("Exception in thread \"main\" {}: {}", e.type_name(), m),
    }
    std::process::exit(1);
}

pub fn throwable_builtin(type_name: &str, message: &str) -> Box<JavaThrowable> {
    Box::new(JavaThrowable { chain: builtin_chain(type_name), message: Some(message.to_string()) })
}
pub fn builtin_chain(type_name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = type_name.to_string();
    loop {
        out.push(cur.clone());
        let parent = builtin_parent(&cur);
        match parent { Some(p) => { if p == cur { break; } cur = p; } None => break }
        if out.len() > 16 { break; }
    }
    out
}
fn builtin_parent(q: &str) -> Option<String> {
    let p = match q {
        "java.lang.Object" => return None,
        "java.lang.Throwable" => "java.lang.Object",
        "java.lang.Exception" => "java.lang.Throwable",
        "java.lang.RuntimeException" => "java.lang.Exception",
        "java.lang.Error" => "java.lang.Throwable",
        "java.lang.LinkageError" => "java.lang.Error",
        "java.lang.ExceptionInInitializerError" => "java.lang.LinkageError",
        "java.lang.ArithmeticException" | "java.lang.NullPointerException" | "java.lang.ClassCastException"
        | "java.lang.IllegalStateException" | "java.lang.IllegalArgumentException"
        | "java.lang.NoSuchElementException" | "java.lang.UnsupportedOperationException"
        | "java.lang.IndexOutOfBoundsException" => "java.lang.RuntimeException",
        "java.lang.NumberFormatException" => "java.lang.IllegalArgumentException",
        "java.lang.ArrayIndexOutOfBoundsException" => "java.lang.IndexOutOfBoundsException",
        "java.io.IOException" => "java.lang.Exception",
        "java.lang.InterruptedException" => "java.lang.Exception",
        _ => "java.lang.Exception",
    };
    Some(p.to_string())
}

/// Completion channel for try bodies containing return/break/continue
/// crossing statements (translator-generated; not Java-visible).
#[derive(Clone, Debug)]
pub enum TryCompletion<T> {
    ReturnValue(T),
    ReturnUnit,
    Break(String),
    Continue(String),
}

// ---------- printing ----------
pub fn println_str(s: &str) { println!("{s}"); }
pub fn println_int(v: i32) { println!("{v}"); }
pub fn println_long(v: i64) { println!("{v}"); }
pub fn println_double(v: f64) { println!("{}", java_double_to_string(v)); }
pub fn println_float(v: f32) { println!("{}", java_double_to_string(v as f64)); }
pub fn println_bool(v: bool) { println!("{v}"); }
pub fn println_char(v: u16) { println!("{}", char::from_u32(v as u32).unwrap_or('\u{fffd}')); }
pub fn println_obj(s: &str) { println!("{s}"); }
pub fn print_str(s: &str) { print!("{s}"); }
pub fn print_int(v: i32) { print!("{v}"); }
pub fn print_long(v: i64) { print!("{v}"); }
pub fn print_double(v: f64) { print!("{}", java_double_to_string(v)); }
pub fn print_bool(v: bool) { print!("{v}"); }
pub fn print_char(v: u16) { print!("{}", char::from_u32(v as u32).unwrap_or('\u{fffd}')); }
pub fn print_obj(s: &str) { print!("{s}"); }

// ---------- misc helpers ----------
pub fn require_non_null<T>(t: T) -> T { t }
pub fn java_equals_obj(a: &str, b: &str) -> bool { a == b }
pub fn object_to_string(s: &str) -> String { s.to_string() }
pub fn unwrap_ref<T>(o: Option<T>) -> T {
    match o { Some(v) => v, None => panic!("java.lang.NullPointerException") }
}
pub fn array_len<T>(a: &JavaArray<T>) -> i32 { a.len() }
pub fn string_array_join(parts: &[String]) -> String { parts.join("") }

// --- dispatch helpers referenced by compatibility mapping (translator-selected) ---
pub fn utf16_len_str(s: &str) -> i32 { utf16_len(s) }
pub fn substring_call1(s: &str, start: i32) -> String { substring_from(s, start) }
pub fn substring_call2(s: &str, start: i32, end: i32) -> String { substring_utf16(s, start, end) }
pub fn string_upper(s: &str) -> String { s.to_uppercase() }
pub fn string_lower(s: &str) -> String { s.to_lowercase() }
pub fn char_at_call(s: &str, i: i32) -> u16 { char_at_utf16(s, i) }
pub fn string_starts(s: &str, p: &str) -> bool { s.starts_with(p) }
pub fn string_ends(s: &str, p: &str) -> bool { s.ends_with(p) }
pub fn string_equals_ignore_case(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }
pub fn string_compare_ignore(a: &str, b: &str) -> i32 { string_compare(&a.to_lowercase(), &b.to_lowercase()) }
pub fn string_index_of_from(s: &str, needle: &str, from: i32) -> i32 { string_index_of(s, needle, from) }
pub fn string_is_empty(s: &str) -> bool { s.is_empty() }
pub fn string_replace_call(s: &str, from: &str, to: &str) -> String { string_replace(s, from, to) }
pub fn string_replace_char_call(s: &str, from: u16, to: u16) -> String { string_replace_char(s, from, to) }
pub fn math_random() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x2545F491);
    let mut r = JavaRandom::new_seed(nanos as i64);
    r.next_double()
}
pub fn arrays_sort_int(a: &mut JavaArray<i32>) { a.v.sort_unstable(); }
pub fn arrays_sort_obj<T: PartialOrd>(a: &mut JavaArray<T>) { a.v.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)); }
pub fn arrays_as_list_int(v: Vec<i32>) -> JavaArrayList<i32> { JavaArrayList { v } }
pub fn arrays_to_string(a: &JavaArray<i32>) -> String {
    let inner: Vec<String> = a.v.iter().map(|x| x.to_string()).collect();
    format!("[{}]", inner.join(", "))
}
pub fn arrays_to_string_str(a: &JavaArray<String>) -> String {
    format!("[{}]", a.v.join(", "))
}
pub fn arrays_equals_int(a: &JavaArray<i32>, b: &JavaArray<i32>) -> bool { a.v == b.v }
pub fn collections_sort<T: PartialOrd>(l: &mut JavaArrayList<T>) { l.v.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)); }
pub fn collections_reverse<T>(l: &mut JavaArrayList<T>) { l.v.reverse(); }
pub fn collections_singleton<T>(x: T) -> JavaArrayList<T> { let mut v = Vec::new(); v.push(x); JavaArrayList { v } }
pub fn collections_empty_list<T>() -> JavaArrayList<T> { JavaArrayList::new() }
pub fn collections_max<T: Clone + PartialOrd>(c: &JavaArrayList<T>) -> T { c.v.iter().max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)).cloned().expect("NoSuchElementException") }
pub fn collections_min<T: Clone + PartialOrd>(c: &JavaArrayList<T>) -> T { c.v.iter().min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)).cloned().expect("NoSuchElementException") }
pub fn arrays_copy_of<T: Clone + Default>(a: &JavaArray<T>, len: i32) -> JavaArray<T> {
    let mut v = a.v.clone(); v.resize(len.max(0) as usize, T::default()); JavaArray { v }
}
pub fn arrays_equals_obj<T: PartialEq>(a: &JavaArray<T>, b: &JavaArray<T>) -> bool { a.v == b.v }
pub fn collections_fill<T: Clone>(l: &mut JavaArrayList<T>, x: T) { for e in l.v.iter_mut() { *e = x.clone(); } }
pub fn objects_equals_str(a: &str, b: &str) -> bool { a == b }
pub fn objects_hash_str(s: &str) -> i32 { java_string_hash(s) }
pub fn objects_to_string(s: &str) -> String { s.to_string() }
pub fn identity_hash(addr: usize) -> i32 { (addr as u64).wrapping_mul(0x9E3779B97F4A7C15) as i32 }
pub fn require_selector_nonnull<T: ?Sized>(v: &T) {
    // Generated reference values are non-null by construction (Option handled at assignment sites);
    // the check documents the Java NPE point. Null literals assigned to reference vars become
    // None at Option-typed fields; switch selectors of String/enum/dyn type are values here.
    let _ = v;
}
pub fn string_from_char_array(a: &JavaArray<u16>) -> String {
    let units: Vec<u16> = a.v.clone();
    String::from_utf16(&units).unwrap_or_else(|_| panic!("java.lang.IllegalArgumentException: unpaired surrogate in char[]"))
}
pub fn instanceof_check<T: 'static>(v: &dyn std::any::Any) -> bool {
    v.is::<T>()
}
pub fn downcast_rc<T: 'static>(v: impl std::any::Any) -> Option<std::rc::Rc<T>> {
    None::<std::rc::Rc<T>>.or_else(|| {
        // not used by current generated shapes (dyn paths use Rc::downcast directly); kept for API completeness
        let _ = &v;
        None
    })
}
pub fn cast_rc<T: 'static>(v: std::rc::Rc<dyn std::any::Any>) -> std::rc::Rc<T> {
    std::rc::Rc::downcast::<T>(v).unwrap_or_else(|_| panic!("java.lang.ClassCastException"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_view_semantics() {
        assert_eq!(utf16_len("hello"), 5);
        assert_eq!(utf16_len("a\u{1F600}b"), 4); // emoji = 2 UTF-16 units
        assert_eq!(char_at_utf16("a\u{1F600}b", 1), 0xD83D); // high surrogate
        assert_eq!(substring_utf16("hello", 1, 3), "el");
    }

    #[test]
    fn random_sequence_is_reproducible() {
        let mut a = JavaRandom::new_seed(42);
        let mut b = JavaRandom::new_seed(42);
        for _ in 0..5 { assert_eq!(a.next_int(), b.next_int()); }
        let mut c = JavaRandom::new_seed(42);
        let v = c.next_int_bound(100);
        assert!((0..100).contains(&v));
    }

    #[test]
    fn double_formatting_matches_java() {
        assert_eq!(java_double_to_string(2.0), "2.0");
        assert_eq!(java_double_to_string(0.5), "0.5");
        assert_eq!(java_double_to_string(f64::INFINITY), "Infinity");
        assert_eq!(java_double_to_string(f64::NAN), "NaN");
    }

    #[test]
    fn string_helpers_and_builder() {
        assert!(string_contains("hello world", "wor"));
        assert_eq!(string_index_of("hello", "ll", 0), 2);
        assert_eq!(string_trim("  hi\t"), "hi");
        let mut sb = JavaStringBuilder::new();
        sb.append_str("a").append_int(7);
        assert_eq!(sb.to_java_string(), "a7");
        assert_eq!(sb.length(), 2);
    }

    #[test]
    fn throwable_chain_and_division() {
        assert!(throwable_builtin("java.lang.ArithmeticException", "/ by zero").is_a("java.lang.RuntimeException"));
        assert!(div_int(1, 0).is_err());
        assert_eq!(div_int(7, 2).unwrap(), 3);
        assert_eq!(rem_int(-7, 2).unwrap(), -1);
    }

    #[test]
    fn throwable_get_message_public_api() {
        // Generated dynamic-receiver code calls `__r.getMessage()` on a
        // Box<JavaThrowable>. Java's getMessage() is nullable: None means
        // no detail message (null), Some("") is an empty detail message —
        // the two must stay distinguishable.
        let __r = throwable_builtin("java.lang.IllegalStateException", "boom");
        assert_eq!(__r.getMessage(), Some("boom".to_string()));
        assert_eq!(__r.java_getMessage_nullable(), Some("boom".to_string()));
        assert_eq!(__r.java_getMessage(), "boom"); // legacy String surface preserved

        let no_msg = JavaThrowable::with_chain_nullable(vec!["java.lang.Exception".to_string()], None);
        assert_eq!(no_msg.getMessage(), None);
        assert_eq!(no_msg.java_getMessage_nullable(), None);
        assert_eq!(no_msg.java_getMessage(), ""); // legacy surface: null reads as ""

        let empty = JavaThrowable::with_chain(vec!["java.lang.Exception".to_string()], "");
        assert_eq!(empty.getMessage(), Some("".to_string()));
        assert_eq!(empty.java_getMessage(), "");
    }

    #[test]
    fn throwable_to_string_public_api() {
        // Dynamic-receiver generated code calls `__r.toString()`; it must
        // resolve and match Java Throwable.toString(): simple name plus
        // ": message" iff the detail message is non-null.
        let __r = throwable_builtin("java.lang.IllegalStateException", "boom");
        assert_eq!(__r.toString(), "java.lang.IllegalStateException: boom");
        assert_eq!(__r.toString(), __r.java_toString());
        assert_eq!(__r.toString(), __r.to_java_string());

        let no_msg = JavaThrowable::with_chain_nullable(vec!["java.lang.Exception".to_string()], None);
        assert_eq!(no_msg.toString(), "java.lang.Exception");

        let empty = JavaThrowable::with_chain(vec!["java.lang.Exception".to_string()], "");
        assert_eq!(empty.toString(), "java.lang.Exception: ");
    }

    #[test]
    fn throwable_builtin_hierarchy_chains() {
        // InterruptedException spelling and LinkageError branch of the
        // runtime hierarchy (catch dispatch is chain-based).
        let ie = throwable_builtin("java.lang.InterruptedException", "x");
        assert!(ie.is_a("java.lang.InterruptedException"));
        assert!(ie.is_a("java.lang.Exception"));
        assert!(ie.is_a("java.lang.Throwable"));
        assert!(!ie.is_a("java.lang.RuntimeException"));

        let le = throwable_builtin("java.lang.LinkageError", "x");
        assert!(le.is_a("java.lang.LinkageError"));
        assert!(le.is_a("java.lang.Error"));
        assert!(le.is_a("java.lang.Throwable"));

        let eie = throwable_builtin("java.lang.ExceptionInInitializerError", "x");
        assert_eq!(eie.chain, vec![
            "java.lang.ExceptionInInitializerError",
            "java.lang.LinkageError",
            "java.lang.Error",
            "java.lang.Throwable",
            "java.lang.Object",
        ]);
    }

    #[test]
    fn collections_behave() {
        let mut l: JavaArrayList<i32> = JavaArrayList::new();
        l.add(3); l.add(1); l.add(2);
        assert_eq!(l.size(), 3);
        assert!(l.contains(&2));
        assert_eq!(l.index_of(&2), 2);
        let mut m: JavaHashMap<String, i32> = JavaHashMap::new();
        m.put("k".to_string(), 9);
        assert_eq!(m.get(&"k".to_string()), Some(9));
        assert!(m.contains_key(&"k".to_string()));
    }
}
