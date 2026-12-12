// Code that F2 no-flag-argument must leave alone, in a TSX file. No line ends with the expect
// marker. This file is test data: it is not compiled.

function label(on: boolean) {
  if (on) {
    return <span>on</span>;
  } else {
    return <span>off</span>;
  }
}

export function badge(on: boolean) {
  if (on) {
    return <span>on</span>;
  }
  return <span>off</span>;
}

export class Panel extends Base {
  override render(compact: boolean) {
    if (compact) {
      return <small>panel</small>;
    } else {
      return <p>panel</p>;
    }
  }

  private body(compact: boolean) {
    if (compact) {
      return <small>panel</small>;
    } else {
      return <p>panel</p>;
    }
  }
}

export const title = (count: number) => {
  if (count > 1) {
    return <h2>many</h2>;
  } else {
    return <h1>one</h1>;
  }
};

export class Widget extends Base {
  constructor(compact: boolean) {
    super();
    if (compact) {
      this.size = 1;
    } else {
      this.size = 2;
    }
  }
}

export function aBodyWithNoElse(on: boolean) {
  if (on) {
    return <span>on</span>;
  }
}

export function anIfWithAnElseThatIsFollowedByMore(on: boolean) {
  let view;
  if (on) {
    view = <span>on</span>;
  } else {
    view = <span>off</span>;
  }
  finish();
  return view;
}

export function theBooleanIsUsedLater(on: boolean) {
  if (on) {
    show();
  } else {
    hide();
  }
  record(on);
}

export function theConditionIsAProperty(on: boolean) {
  if (this.on) {
    return <span>on</span>;
  } else {
    return <span>off</span>;
  }
}
