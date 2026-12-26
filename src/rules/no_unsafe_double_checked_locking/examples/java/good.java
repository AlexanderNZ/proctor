// Code that C3 no-unsafe-double-checked-locking must leave alone. This file is test
// data: it is not compiled.

import java.util.logging.Logger;

class Good {
    private static final Logger LOG = Logger.getLogger("good");

    private static volatile Helper staticVolatile;
    private volatile Helper volatileField;
    private volatile Helper copied;
    private Helper plain;
    private Helper notLocked;
    private Helper missedByDesign;
    private Helper other;
    private final Object lock = new Object();
    private boolean ready;

    // The classic form, where the field is `volatile`.
    static Helper classic() {
        if (staticVolatile == null) {
            synchronized (Good.class) {
                if (staticVolatile == null) {
                    staticVolatile = new Helper();
                }
            }
        }
        return staticVolatile;
    }

    // The same with an instance field and `this`.
    Helper withThis() {
        if (volatileField == null) {
            synchronized (this) {
                if (volatileField == null) {
                    this.volatileField = new Helper();
                }
            }
        }
        return volatileField;
    }

    // The local-copy form, where the field is `volatile`.
    Helper localCopy() {
        Helper result = copied;
        if (result == null) {
            synchronized (this) {
                result = copied;
                if (result == null) {
                    copied = result = new Helper();
                }
            }
        }
        return result;
    }

    // A synchronized getter: one lock, no check before it.
    synchronized Helper synchronizedGetter() {
        if (plain == null) {
            plain = new Helper();
        }
        return plain;
    }

    // The lock is first and the only check is inside it.
    Helper lockFirst() {
        synchronized (lock) {
            if (plain == null) {
                plain = new Helper();
            }
            return plain;
        }
    }

    // One `null` check, and no lock.
    Helper noLock() {
        if (notLocked == null) {
            notLocked = new Helper();
        }
        return notLocked;
    }

    // The check is not a comparison with `null`.
    void notANullCheck() {
        if (!ready) {
            synchronized (this) {
                if (!ready) {
                    plain = new Helper();
                    ready = true;
                }
            }
        }
    }

    // The checks use `!=`, so the body is the case where the field is set.
    void notEqual() {
        if (plain != null) {
            synchronized (this) {
                if (plain != null) {
                    plain = null;
                }
            }
        }
    }

    // The lock is in the `else` branch, not in the body of the check.
    Helper elseBranch() {
        if (plain != null) {
            return plain;
        } else {
            synchronized (this) {
                if (plain == null) {
                    plain = new Helper();
                }
                return plain;
            }
        }
    }

    // Missed by design: the first assignment is a local, so the name it binds is not a
    // field, and nothing backtracks to the later assignment of the field.
    Helper missedByDesign() {
        if (missedByDesign == null) {
            synchronized (this) {
                if (missedByDesign == null) {
                    Helper tmp;
                    tmp = new Helper();
                    missedByDesign = tmp;
                }
            }
        }
        return missedByDesign;
    }

    // The field is declared in a superclass, which this file does not show.
    static class Child extends Parent {
        Helper get() {
            if (inherited == null) {
                synchronized (this) {
                    if (inherited == null) {
                        inherited = new Helper();
                    }
                }
            }
            return inherited;
        }
    }

    // The inner check assigns nothing: it is a check, not a lazy initialisation.
    void checkOnly() {
        if (other == null) {
            synchronized (this) {
                if (other == null) {
                    LOG.warning("no helper");
                }
            }
        }
    }

    // A volatile field declared with two names.
    private volatile Helper left, right;

    Helper twoNames() {
        if (right == null) {
            synchronized (this) {
                if (right == null) {
                    right = new Helper();
                }
            }
        }
        return right;
    }
}

// The holder-class idiom.
class Holder {
    private static class Lazy {
        static final Helper INSTANCE = new Helper();
    }

    static Helper get() {
        return Lazy.INSTANCE;
    }
}
