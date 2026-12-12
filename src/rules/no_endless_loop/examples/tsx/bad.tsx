// Code that R7a no-endless-loop must flag, in a TSX file. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

export function Poller() {
  const run = async () => {
    while (true) { // proctor: expect
      await poll();
    }
  };
  return <button onClick={run}>poll</button>;
}

export function Spinner() {
  for (;;) { // proctor: expect
    spin();
  }
  return <p>never shown</p>;
}

export function Ticker() {
  do { // proctor: expect
    tick();
  } while (true);
  return <p>never shown</p>;
}
