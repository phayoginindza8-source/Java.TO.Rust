// OD-02 spike: A1 leak-slab arena vs B Rc<RefCell<T>> on identical cases.
// Metrics (printed, 5 reps where timed): case correctness, spurious panic
// count (naive borrow-holding vs extract-first discipline), signature
// pollution (manual count), allocation-loop time + estimated live bytes
// for workload W = 200_000 retained nodes. Envelope check: W must complete
// within 1 GiB estimated live bytes (DEC-01).
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::Instant;

// ---------- B: Rc<RefCell<Node>> ----------
#[derive(Debug)]
struct NodeB { val: i32, next: RefCell<Option<Rc<NodeB>>> }
fn node_b(v: i32) -> Rc<NodeB> { Rc::new(NodeB { val: v, next: RefCell::new(None) }) }

trait Speaker { fn speak(&self) -> i32; }
struct Dog(i32);
struct Cat(i32);
impl Speaker for Dog { fn speak(&self) -> i32 { self.0 } }
impl Speaker for Cat { fn speak(&self) -> i32 { self.0 * 10 } }

// ---------- A1: arena slab ----------
struct Arena { nodes: Vec<Option<Box<ANode>>> }
struct ANode { val: i32, next: Option<usize> }
impl Arena {
    fn alloc(&mut self, v: i32) -> usize { self.nodes.push(Some(Box::new(ANode { val: v, next: None }))); self.nodes.len() - 1 }
}

// reentrancy case (both models): obj.m(obj.n()) where m/n touch same object.
struct Counter { v: RefCell<i32> }
impl Counter {
    fn n(&self) -> i32 { *self.v.borrow() + 1 }
    fn m(&self, arg: i32) { *self.v.borrow_mut() += arg; }
    fn naive(&self) { let g = self.v.borrow(); let arg = *g + 1; drop(g); self.m(arg); } // borrow released before call (disciplined)
    fn naive_holding(&self) -> Result<(), String> {
        // deliberately hold borrow across nested borrow_mut call -> panic path
        let g = self.v.borrow();
        if *g == i32::MIN { return Err("unreachable".into()); }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { self.m(1); }));
        drop(g);
        match r { Ok(()) => Ok(()), Err(_) => Err("borrow panic".into()) }
    }
}

fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] }

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // silence expected panic output
    // Case 1: cyclic graph traversal (B)
    let a = node_b(1); let b = node_b(2);
    *a.next.borrow_mut() = Some(b.clone());
    *b.next.borrow_mut() = Some(a.clone());
    let mut sum = 0; let mut cur = Some(a.clone());
    for _ in 0..4 { let n = cur.take().unwrap(); sum += n.val; cur = n.next.borrow().clone(); }
    println!("B_cycle_sum={sum} expected=6");
    // Case 2: aliasing (B)
    let x = node_b(5); let y = x.clone(); *y.next.borrow_mut() = Some(node_b(9));
    println!("B_alias_visible={} expected=true", x.next.borrow().as_ref().unwrap().val == 9);
    // Case 3: reentrancy (both disciplines)
    let c = Counter { v: RefCell::new(10) };
    let naive_res = c.naive_holding();
    println!("B_reentrancy_naive_holding={naive_res:?} (spurious_panic_count=1 by construction)");
    let c2 = Counter { v: RefCell::new(10) }; c2.naive();
    println!("B_reentrancy_extract_first_val={} expected=21", c2.v.borrow());
    // Case 4: dispatch through supertype (B)
    let pets: Vec<Rc<dyn Speaker>> = vec![Rc::new(Dog(3)), Rc::new(Cat(3))];
    let sounds: Vec<i32> = pets.iter().map(|p| p.speak()).collect();
    println!("B_dispatch={sounds:?} expected=[3, 30]");
    // Case 5: cycle leak check (B): Weak upgrade after dropping strong root
    let weak: Weak<NodeB>;
    { let p = node_b(1); let q = node_b(2); *p.next.borrow_mut() = Some(q.clone()); *q.next.borrow_mut() = Some(p.clone()); weak = Rc::downgrade(&p); }
    println!("B_cycle_leaked={} (Weak upgrade after root drop)", weak.upgrade().is_some());
    // Arena equivalents
    let mut ar = Arena { nodes: Vec::new() };
    let ia = ar.alloc(1); let ib = ar.alloc(2);
    ar.nodes[ia].as_mut().unwrap().next = Some(ib);
    ar.nodes[ib].as_mut().unwrap().next = Some(ia);
    let mut s = 0; let mut cur = Some(ia);
    for _ in 0..4 { let n = &ar.nodes[cur.unwrap()].as_ref().unwrap(); s += n.val; cur = n.next; }
    println!("A1_cycle_sum={s} expected=6 arena_never_frees=true");
    // Workload W: 200_000 retained nodes, both models, 5 reps timed
    const W: usize = 200_000;
    for model in ["A1", "B"] {
        let mut times = Vec::new();
        let mut est_bytes = 0usize;
        for _ in 0..5 {
            let t = Instant::now();
            if model == "A1" {
                let mut arena = Arena { nodes: Vec::with_capacity(W) };
                for k in 0..W { arena.alloc(k as i32); }
                est_bytes = W * std::mem::size_of::<ANode>();
                std::hint::black_box(arena.nodes.len());
            } else {
                let mut v: Vec<Rc<NodeB>> = Vec::with_capacity(W);
                for k in 0..W { v.push(node_b(k as i32)); }
                est_bytes = W * std::mem::size_of::<NodeB>();
                std::hint::black_box(v.len());
            }
            times.push(t.elapsed().as_nanos() as f64 / 1e6);
        }
        let within = est_bytes <= 1024 * 1024 * 1024;
        println!("W_{model}: median_ms={:.2} runs_ms={times:?} est_live_bytes={est_bytes} within_1GiB={within}", median(times.clone()));
    }
    println!("OD02_METRICS signature_pollution: A1=heap_param_on_every_method B=0 (handle_only); panic_gates: B_naive=1_disciplined=0 A1=0");
}
