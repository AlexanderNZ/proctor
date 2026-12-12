// Code that R7a no-endless-loop must leave alone. This file is test data: it is not compiled.
//
// `while (!done)` and `while (it.hasNext())` can run forever too, but a pattern cannot tell: the
// rule misses them by design. They are here so that a change that starts to flag them is noticed.

export function aBoundedFor() {
  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt++) {
    tryOnce(attempt);
  }
}

export function aForWithOnlyACondition(n: number) {
  let i = 0;
  for (; i < n;) {
    i++;
  }
}

export function aForWithAnInitializerAndACondition(n: number) {
  for (let i = 0; i < n;) {
    i++;
  }
}

export function aForWithAConditionAndAnUpdate(n: number) {
  let i = 0;
  for (; i < n; i++) {
    poll();
  }
}

export function aForOf(items: string[]) {
  for (const item of items) {
    handle(item);
  }
}

export function aForIn(record: Record<string, number>) {
  for (const key in record) {
    handle(key);
  }
}

export function whileNotDone(done: boolean) {
  while (!done) {
    done = poll();
  }
}

export function whileTheIteratorHasMore(it: Iterator<string>) {
  while (it.hasNext()) {
    handle(it.next());
  }
}

export function whileADeadline(deadline: number) {
  while (Date.now() < deadline) {
    poll();
  }
}

export function whileAFlagThatIsNamedTrue(isTrue: boolean) {
  while (isTrue) {
    poll();
  }
}

export function whileTrueAndSomethingElse(other: boolean) {
  while (true && other) {
    poll();
  }
}

export function whileNotFalse() {
  while (!false) {
    poll();
  }
}

export function doWhileACondition(n: number) {
  let i = 0;
  do {
    i++;
  } while (i < n);
}

export function doWhileNotDone(done: boolean) {
  do {
    done = poll();
  } while (!done);
}

export function aLoopWordInTextAndComments() {
  // while (true) { } and for (;;) { } in a comment are not loops.
  return "while (true) { } for (;;) { }";
}
