// Code that R7a no-endless-loop must leave alone, in a TSX file. This file is test data: it is not
// compiled.

export function List({ items }: { items: string[] }) {
  const rows = [];
  for (let i = 0; i < items.length; i++) {
    rows.push(<li key={i}>{items[i]}</li>);
  }
  return <ul>{rows}</ul>;
}

export function Drain({ queue }: { queue: Queue }) {
  let done = false;
  while (!done) {
    done = queue.drain();
  }
  return <p>drained</p>;
}

export function Rest({ n }: { n: number }) {
  let i = 0;
  for (; i < n;) {
    i++;
  }
  return <p>{i}</p>;
}
