use std::time::Instant;
fn main() {
    let src = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut p = tree_sitter::Parser::new();
    p.set_language(&tree_sitter_java::language()).unwrap();
    let t = Instant::now();
    let tree = p.parse(&src, None).unwrap();
    println!("root_kind={} has_error={} elapsed_us={}", tree.root_node().kind(), tree.root_node().has_error(), t.elapsed().as_micros());
}
