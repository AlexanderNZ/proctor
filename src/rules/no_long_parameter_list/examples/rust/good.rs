// X1 `no-long-parameter-list`: near misses. Each declaration here takes at most seven
// parameters by the rule's count, or is one that the rule does not count.

// Seven parameters: the default threshold passes.
fn book(guest: &str, room: u32, from: Date, to: Date, adults: u32, children: u32, note: &str) {}

// Seven parameters, one of them a tuple pattern of three names: a pattern is one parameter.
fn plan((x, y, z): (u32, u32, u32), b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}

// Seven parameters, one of them with an attribute: the attribute is not a parameter.
fn tuned(#[cfg(test)] a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}

struct Hotel;

impl Hotel {
    // Seven and `self`, `&self`, `&mut self` and `mut self`: the receiver is not a parameter.
    fn one(self, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}
    fn two(&self, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}
    fn three(&mut self, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}
    fn four(mut self, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}

    // Seven and a typed receiver.
    fn pinned(self: Pin<&mut Self>, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}
    fn boxed(self: Box<Self>, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32) {}
}

// A method of `impl Trait for Type` with nine: the trait fixed the list, and it is counted there.
impl Desk for Hotel {
    fn check_in(&self, a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32, i: u32) {}
}

// A function in an `extern` block with nine: it describes a function written elsewhere.
extern "C" {
    fn native_book(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32, i: u32, ...);
}

// An `extern "C" fn` with nine: its list is fixed by the code that calls it.
extern "C" fn callback(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32, i: u32) {}

fn outer(items: Vec<u32>) {
    // A closure with eight, passed as an argument: the function it is passed to fixed its list.
    run(|a, b, c, d, e, f, g, h| a + h);

    // A closure with seven in a `let`.
    let seven = |a, b, c, d, e, f, g| a;

    // A closure with eight that is not the value of a `let`.
    hold(Box::new(|a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32| a));
}
