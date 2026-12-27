// X1 `no-long-parameter-list`: each kind of declaration that the rule counts, with eight
// parameters, one past the default of seven. The finding starts at the name.

// A free function.
fn book(guest: &str, room: u32, from: Date, to: Date, adults: u32, children: u32, breakfast: bool, note: &str) {} // proctor: expect

// A free function whose list runs over many lines: the finding is on the line of its name.
pub fn quote( // proctor: expect
    guest: &str,
    room: u32,
    from: Date,
    to: Date,
    adults: u32,
    children: u32,
    breakfast: bool,
    note: &str,
) -> Money {
    Money::zero()
}

struct Hotel;

impl Hotel {
    // A method of an inherent `impl`, with `self` and eight more.
    fn reserve(&mut self, guest: &str, room: u32, from: Date, to: Date, adults: u32, children: u32, breakfast: bool, note: &str) {} // proctor: expect

    // An associated function of an inherent `impl`: a constructor.
    pub fn new(name: String, rooms: u32, floors: u32, city: String, street: String, stars: u8, open: bool, phone: String) -> Self { // proctor: expect
        Hotel
    }
}

trait Desk {
    // A trait's method with no body.
    fn check_in(&self, guest: &str, room: u32, from: Date, to: Date, adults: u32, children: u32, breakfast: bool, note: &str); // proctor: expect

    // A trait's method with a body.
    fn check_out(&self, guest: &str, room: u32, from: Date, to: Date, adults: u32, children: u32, paid: bool, note: &str) {} // proctor: expect
}

fn outer() {
    // A `fn` declared inside a function.
    fn inner(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32) {} // proctor: expect

    // A closure that is the value of a `let`, with typed parameters.
    let typed = |a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32| a + h; // proctor: expect

    // A closure that is the value of a `let`, with untyped parameters, one of them `_`.
    let untyped = |a, b, c, d, e, f, g, _| a; // proctor: expect
}
