// Code that F2 no-flag-argument must flag. Each flagged line ends with the expect marker. The
// finding starts at `function` for an exported function declaration, at the arrow or the function
// expression for an exported constant, and at the method name for a class method. This file is
// test data: it is not compiled.

export function save(overwrite: boolean) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export function theFlagIsNegated(overwrite: boolean) { // proctor: expect
  if (!overwrite) {
    writeNew();
  } else {
    writeOver();
  }
}

export function theFlagIsTheSecondBoolean(verbose: boolean, overwrite: boolean) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export function theNegatedFlagIsTheSecondBoolean(verbose: boolean, overwrite: boolean) { // proctor: expect
  if (!overwrite) {
    writeNew();
  } else {
    writeOver();
  }
}

export function theFlagFollowsOtherParameters(path: string, retries: number, overwrite: boolean) { // proctor: expect
  if (overwrite) {
    writeOver(path, retries);
  } else {
    writeNew(path, retries);
  }
}

export function aLineCommentComesBeforeTheIf(overwrite: boolean) { // proctor: expect
  // Two ways to save, picked by the flag.
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export function aBlockCommentComesBeforeTheIf(overwrite: boolean) { // proctor: expect
  /* Two ways to save, picked by the flag. */
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export function anOptionalBoolean(overwrite?: boolean) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export function aDefaultOfTrueWithNoType(overwrite = true) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export function aDefaultOfFalseWithNoType(overwrite = false) { // proctor: expect
  if (!overwrite) {
    writeNew();
  } else {
    writeOver();
  }
}

export function aTypedBooleanWithADefault(overwrite: boolean = false) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export async function anAsyncFunction(overwrite: boolean) { // proctor: expect
  if (overwrite) {
    await writeOver();
  } else {
    await writeNew();
  }
}

export function noBraces(fast: boolean) { // proctor: expect
  if (fast) return 1; else return 2;
}

// An `else if` chain has an `else`, so the flag still picks the first branch against the rest.
export function anElseIfChain(overwrite: boolean) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else if (cached()) {
    writeCached();
  } else {
    writeNew();
  }
}

export default function theDefaultExport(overwrite: boolean) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}

export const anArrowFunction = (overwrite: boolean) => { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
};

export const anAsyncArrowFunction = async (overwrite: boolean) => { // proctor: expect
  if (!overwrite) {
    await writeNew();
  } else {
    await writeOver();
  }
};

export const anArrowFunctionWithAnOptionalBoolean = (overwrite?: boolean) => { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
};

export const anArrowFunctionWithADefault = (overwrite = false) => { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
};

export const aFunctionExpression = function (overwrite: boolean) { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
};

export let anExportedLet = (overwrite: boolean) => { // proctor: expect
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
};

export class Store {
  aMethod(overwrite: boolean) { // proctor: expect
    if (overwrite) {
      this.writeOver();
    } else {
      this.writeNew();
    }
  }

  public aPublicMethod(overwrite: boolean) { // proctor: expect
    if (!overwrite) {
      this.writeNew();
    } else {
      this.writeOver();
    }
  }

  static aStaticMethod(overwrite = false) { // proctor: expect
    if (overwrite) {
      writeOver();
    } else {
      writeNew();
    }
  }

  async anAsyncMethod(overwrite: boolean) { // proctor: expect
    if (overwrite) {
      await this.writeOver();
    } else {
      await this.writeNew();
    }
  }

  theFlagIsTheSecondBoolean(verbose: boolean, overwrite?: boolean) { // proctor: expect
    if (overwrite) {
      this.writeOver();
    } else {
      this.writeNew();
    }
  }
}

export default class TheDefaultExportedClass {
  aMethod(overwrite: boolean) { // proctor: expect
    if (overwrite) {
      this.writeOver();
    } else {
      this.writeNew();
    }
  }
}

export abstract class AnAbstractClass {
  aMethod(overwrite: boolean) { // proctor: expect
    if (overwrite) {
      this.writeOver();
    } else {
      this.writeNew();
    }
  }
}
