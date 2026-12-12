// Code that F2 no-flag-argument must leave alone. No line ends with the expect marker. This file
// is test data: it is not compiled.

public class Good extends Base implements Thing {
    private void aPrivateMethod(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    protected void aProtectedMethod(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    void aPackageMethod(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    @Override
    public void anOverride(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    @Override public void anOverrideOnTheSameLine(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    @Deprecated
    @Override
    public void anOverrideWithMoreAnnotations(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    public Good(boolean flag) {
        if (flag) {
            this.mode = 1;
        } else {
            this.mode = 2;
        }
    }

    public void aBodyWithNoElse(boolean flag) {
        if (flag) {
            on();
        }
    }

    public void anIfWithAnElseThatIsFollowedByMore(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
        finish();
    }

    public void aBodyThatStartsWithAGuardAndGoesOn(boolean dryRun) {
        if (dryRun) {
            return;
        }
        write();
    }

    public void anIfWithAnElseAfterOtherWork(boolean flag) {
        prepare();
        if (flag) {
            on();
        } else {
            off();
        }
    }

    public void theBooleanIsUsedLater(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
        record(flag);
    }

    public void theBooleanIsPassedOn(boolean flag) {
        log(flag);
        if (flag) {
            on();
        } else {
            off();
        }
    }

    public void theConditionIsAField(boolean flag) {
        if (this.flag) {
            on();
        } else {
            off();
        }
    }

    public void theConditionIsACall(boolean flag) {
        if (ready()) {
            on();
        } else {
            off();
        }
    }

    public void theConditionHasMoreThanTheFlag(boolean flag, boolean other) {
        if (flag && other) {
            on();
        } else {
            off();
        }
    }

    public void theParameterIsNotABoolean(int count) {
        if (count > 3) {
            on();
        } else {
            off();
        }
    }

    // The condition is the parameter, but the parameter is not a boolean.
    public void theConditionIsAParameterThatIsNotABoolean(int count) {
        if (count) {
            on();
        } else {
            off();
        }
    }

    public int aTernary(boolean flag) {
        return flag ? 1 : 2;
    }

    public abstract void anAbstractMethod(boolean flag);
}

interface Thing {
    // A method declared in an interface: the interface fixes the signature.
    default void aDefaultMethod(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }

    public default void aPublicDefaultMethod(boolean flag) {
        if (flag) {
            on();
        } else {
            off();
        }
    }
}
