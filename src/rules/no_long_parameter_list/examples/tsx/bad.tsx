// X1 `no-long-parameter-list`: each kind of declaration that the rule counts, with eight
// parameters, one past the default of seven. The finding starts at the name.

// A function.
function book(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string): void {} // proctor: expect

// An exported function whose list runs over many lines: the finding is on the line of its name.
export function quote( // proctor: expect
  guest: string,
  room: number,
  from: Date,
  to: Date,
  adults: number,
  children: number,
  breakfast: boolean,
  note: string,
): Money {
  return Money.zero();
}

// A generator function.
function* nights(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string) {} // proctor: expect

// Optional parameters, a default and a rest parameter: each is one. A destructured parameter is
// one as well.
function move(a?: number, b = 1, { c, d, e }: Box, f: number, g: number, h: number, i: number, ...rest: number[]) {} // proctor: expect

// A function with overload signatures: counted once, at its implementation.
function plan(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number): void;
function plan(a: string, b: number, c: number, d: number, e: number, f: number, g: number, h: number): void;
function plan(a: unknown, b: number, c: number, d: number, e: number, f: number, g: number, h: number): void {} // proctor: expect

class Hotel {
  // A constructor with parameter properties: the finding starts at the word `constructor`.
  constructor( // proctor: expect
    private readonly repo: Repo,
    private readonly clock: Clock,
    private readonly mail: Mail,
    private readonly sms: Sms,
    private readonly log: Log,
    private readonly cache: Cache,
    private readonly audit: Audit,
    private readonly metrics: Metrics,
  ) {}

  // A method.
  reserve(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string) {} // proctor: expect

  // An arrow function that is the value of a class field.
  total = (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => a + h; // proctor: expect

  // A function expression that is the value of a class field.
  tax = function (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) { // proctor: expect
    return a + h;
  };
}

abstract class Desk {
  // An abstract method.
  abstract checkIn(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string): void; // proctor: expect
}

interface Rooms {
  // An interface's method.
  hold(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string): Booking; // proctor: expect

  // Three overloads of one method, each with nine: only the first is counted.
  free(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void; // proctor: expect
  free(a: string, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;
  free(a: boolean, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;
}

// A method of an object type.
type Front = {
  greet(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string): void; // proctor: expect
};

// An arrow function that is the value of a variable, with typed parameters.
export const price = (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => a + h; // proctor: expect

// An arrow function that is the value of a variable, with untyped parameters.
const sum = (a, b, c, d, e, f, g, h) => a + h; // proctor: expect

// A function expression that is the value of a variable: the finding starts at the variable.
const fee = function named(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) { // proctor: expect
  return a + h;
};

// A component that takes eight parameters instead of one props object.
function Badge(title: string, body: string, footer: string, image: string, link: string, tags: string[], author: string, date: Date) { // proctor: expect
  return <span title={title}>{body}</span>;
}
