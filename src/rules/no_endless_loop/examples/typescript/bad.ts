// Code that R7a no-endless-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

export function whileTrue() {
  while (true) { // proctor: expect
    poll();
  }
}

export function forWithNothing() {
  for (;;) { // proctor: expect
    poll();
  }
}

export function doWhileTrue() {
  do { // proctor: expect
    poll();
  } while (true);
}

export function aBreakIsNotALimit(ready: Ready) {
  while (true) { // proctor: expect
    if (ready.isSet()) {
      break;
    }
  }
}

export function aBreakInAForIsNotALimit(ready: Ready) {
  for (;;) { // proctor: expect
    if (ready.isSet()) {
      break;
    }
  }
}

export function aBreakInADoIsNotALimit(ready: Ready) {
  do { // proctor: expect
    if (ready.isSet()) {
      break;
    }
  } while (true);
}

export function extraSpaces() {
  while ( true ) { // proctor: expect
    poll();
  }
}

export function aForWithSpacesInside() {
  for ( ; ; ) { // proctor: expect
    poll();
  }
}

export function aLabelledLoop() {
  outer: while (true) { // proctor: expect
    for (;;) { // proctor: expect
      break outer;
    }
  }
}

export const inAnArrowFunction = async () => {
  while (true) { // proctor: expect
    await poll();
  }
};

export class Worker {
  run() {
    while (true) poll(); // proctor: expect
  }
}
