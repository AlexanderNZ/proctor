// X1 `no-long-parameter-list`: near misses. Each declaration here takes at most seven
// parameters by the rule's count, or is one that the rule does not count.

// Seven parameters: the default threshold passes.
function book(guest: string, room: number, from: Date, to: Date, adults: number, children: number, note: string): void {}

// Seven and `this: Foo`: the annotation of the receiver is not a parameter.
function bound(this: Hotel, a: number, b: number, c: number, d: number, e: number, f: number, g: number) {}

// A destructured parameter of ten names: it is one value, the parameter object of the fix.
function send({ to, cc, bcc, subject, body, from, replyTo, sentAt, tags, priority }: Mail) {}

// A rest parameter as the seventh: the rest is one.
function log(a: number, b: number, c: number, d: number, e: number, f: number, ...lines: string[]) {}

// Overload signatures with nine: counted at the implementation, which takes one.
function plan(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;
function plan(...args: unknown[]): void {}

// A function written elsewhere, under `declare`, with nine.
declare function native(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;

declare class Remote {
  call(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;
}

declare global {
  interface Window {
    track(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;
  }
}

// A function type with nine: it is a type, not a declaration.
type Handler = (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => void;

interface Hooks {
  onSave: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => void;
}

class Hotel extends Building {
  // A constructor overload signature with nine: counted at the implementation.
  constructor(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number);
  constructor(...args: number[]) {
    super();
  }

  // A method overload signature with nine: counted at the implementation.
  reserve(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number): void;
  reserve(...args: number[]): void {}

  // An `override` method with nine: the base class fixed the list.
  override open(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) {}

  // An arrow function with one bare name in a class field.
  twice = x => x * 2;
}

// An object literal's method and arrow property with nine: they fill a shape that someone else set.
const handlers = {
  save(a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) {},
  load: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => a,
};

// An arrow function with eight passed as an argument: the function it is passed to fixed its list.
apply((a, b, c, d, e, f, g, h) => a + h);

// An arrow function with seven in a variable.
const seven = (a, b, c, d, e, f, g) => a + g;

// A component whose props are one destructured parameter, and JSX that passes many props.
export function Card({ title, body, footer, image, link, tags, author, date }: CardProps) {
  return <Frame title={title} body={body} footer={footer} image={image} link={link} tags={tags} author={author} date={date} />;
}
