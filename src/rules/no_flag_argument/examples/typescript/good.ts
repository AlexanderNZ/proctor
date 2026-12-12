// Code that F2 no-flag-argument must leave alone. No line ends with the expect marker. This file
// is test data: it is not compiled.

function aFunctionThatIsNotExported(flag: boolean) {
  if (flag) {
    on();
  } else {
    off();
  }
}

const aConstantThatIsNotExported = (flag: boolean) => {
  if (flag) {
    on();
  } else {
    off();
  }
};

class AClassThatIsNotExported {
  aMethod(flag: boolean) {
    if (flag) {
      on();
    } else {
      off();
    }
  }
}

export class Store extends Base {
  private aPrivateMethod(flag: boolean) {
    if (flag) {
      on();
    } else {
      off();
    }
  }

  protected aProtectedMethod(flag: boolean) {
    if (flag) {
      on();
    } else {
      off();
    }
  }

  #aHashPrivateMethod(flag: boolean) {
    if (flag) {
      on();
    } else {
      off();
    }
  }

  override anOverride(flag: boolean) {
    if (flag) {
      on();
    } else {
      off();
    }
  }

  public override aPublicOverride(flag: boolean) {
    if (flag) {
      on();
    } else {
      off();
    }
  }

  constructor(flag: boolean) {
    super();
    if (flag) {
      this.mode = 1;
    } else {
      this.mode = 2;
    }
  }

  aMethodWithNoElse(flag: boolean) {
    if (flag) {
      on();
    }
  }
}

export class AnotherStore {
  constructor(flag: boolean) {
    if (flag) {
      this.mode = 1;
    } else {
      this.mode = 2;
    }
  }
}

export function aBodyWithNoElse(flag: boolean) {
  if (flag) {
    on();
  }
}

export function anIfWithAnElseThatIsFollowedByMore(flag: boolean) {
  if (flag) {
    on();
  } else {
    off();
  }
  finish();
}

export function aBodyThatStartsWithAGuardAndGoesOn(dryRun: boolean) {
  if (dryRun) {
    return;
  }
  write();
}

export function anIfWithAnElseAfterOtherWork(flag: boolean) {
  prepare();
  if (flag) {
    on();
  } else {
    off();
  }
}

export function theBooleanIsUsedLater(flag: boolean) {
  if (flag) {
    on();
  } else {
    off();
  }
  record(flag);
}

export function theBooleanIsPassedOn(flag: boolean) {
  log(flag);
  if (flag) {
    on();
  } else {
    off();
  }
}

export function theConditionIsAProperty(flag: boolean) {
  if (this.flag) {
    on();
  } else {
    off();
  }
}

export function theConditionIsACall(flag: boolean) {
  if (ready()) {
    on();
  } else {
    off();
  }
}

export function theConditionHasMoreThanTheFlag(flag: boolean, other: boolean) {
  if (flag && other) {
    on();
  } else {
    off();
  }
}

export function theParameterIsNotABoolean(count: number) {
  if (count > 3) {
    on();
  } else {
    off();
  }
}

export function theParameterIsANumberWithADefault(count = 1) {
  if (count) {
    on();
  } else {
    off();
  }
}

export function theParameterHasNoTypeAndNoDefault(flag) {
  if (flag) {
    on();
  } else {
    off();
  }
}

export const anArrowFunctionWithAnExpressionBody = (flag: boolean) => (flag ? 1 : 2);

export const aNestedFunctionIsNotExportedItself = () => {
  const inner = (flag: boolean) => {
    if (flag) {
      on();
    } else {
      off();
    }
  };
  return inner;
};

// A function that an `export { .. }` clause exports is not seen as exported. The rule leaves it, so
// a change that starts flagging it is noticed.
export { aFunctionThatIsNotExported as renamed };
