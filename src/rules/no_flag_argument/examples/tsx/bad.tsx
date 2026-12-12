// Code that F2 no-flag-argument must flag, in a TSX file. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

export function label(on: boolean) { // proctor: expect
  if (on) {
    return <span>on</span>;
  } else {
    return <span>off</span>;
  }
}

export const icon = (open: boolean) => { // proctor: expect
  if (!open) {
    return <ClosedIcon />;
  } else {
    return <OpenIcon />;
  }
};

export class Panel {
  render(compact: boolean) { // proctor: expect
    if (compact) {
      return <small>panel</small>;
    } else {
      return <p>panel</p>;
    }
  }
}

export function theFlagIsTheSecondBoolean(compact: boolean, on: boolean) { // proctor: expect
  if (on) {
    return <span>on</span>;
  } else {
    return <span>off</span>;
  }
}

export function aCommentComesBeforeTheIf(on: boolean) { // proctor: expect
  // Two looks, picked by the flag.
  if (on) {
    return <span>on</span>;
  } else {
    return <span>off</span>;
  }
}
