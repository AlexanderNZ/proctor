// Code that C3 no-unsafe-double-checked-locking must catch. Each line that it must
// flag ends with the expect marker. This file is test data: it is not compiled.

import java.util.logging.Logger;

class Bad {
    // The first field is a `static final` logger, declared before every lazy field. A
    // pattern that looked for a field before it knew the name would read this one.
    private static final Logger LOG = Logger.getLogger("bad");
    private static final Object MONITOR = new Object();

    private static Helper instance;
    private Helper other;
    private Helper second;
    private Helper third;
    private Helper fourth;
    private Helper fifth;
    private Helper sixth;
    private Helper first, seventh;
    private final Object lock = new Object();

    // The classic form, with a static field.
    static Helper classic() {
        if (instance == null) {
            synchronized (Bad.class) { // proctor: expect
                if (instance == null) {
                    instance = new Helper();
                }
            }
        }
        return instance;
    }

    // The `null` on the left of the comparison.
    Helper nullOnTheLeft() {
        if (null == other) {
            synchronized (lock) { // proctor: expect
                if (null == other) {
                    other = new Helper();
                }
            }
        }
        return other;
    }

    // The field is written with `this`.
    Helper withThis() {
        if (second == null) {
            synchronized (this) { // proctor: expect
                if (second == null) {
                    this.second = new Helper();
                }
            }
        }
        return second;
    }

    // The local-copy form. The local is assigned first, then the field.
    Helper localCopy() {
        Helper result = third;
        if (result == null) {
            synchronized (this) { // proctor: expect
                result = third;
                if (result == null) {
                    third = result = new Helper();
                }
            }
        }
        return result;
    }

    // The local-copy form with `this` on the field.
    Helper localCopyWithThis() {
        Helper result = this.fourth;
        if (result == null) {
            synchronized (lock) { // proctor: expect
                result = this.fourth;
                if (result == null) {
                    this.fourth = result = new Helper();
                }
            }
        }
        return result;
    }

    // No braces on the first `if`: the lock is the body.
    Helper noBracesOnTheOuterIf() {
        if (fifth == null)
            synchronized (this) { // proctor: expect
                if (fifth == null) {
                    fifth = new Helper();
                }
            }
        return fifth;
    }

    // No braces on the second `if`.
    Helper noBracesOnTheInnerIf() {
        if (sixth == null) {
            synchronized (this) { // proctor: expect
                if (sixth == null)
                    sixth = new Helper();
            }
        }
        return sixth;
    }

    // Work in the body of the second `if` before the assignment.
    Helper workBeforeTheAssignment() {
        if (first == null) {
            synchronized (this) { // proctor: expect
                if (first == null) {
                    LOG.info("building");
                    first = new Helper();
                }
            }
        }
        return first;
    }

    // The field is the second name of a declaration with two.
    Helper theSecondDeclarator() {
        if (seventh == null) {
            synchronized (this) { // proctor: expect
                if (seventh == null) {
                    seventh = new Helper();
                }
            }
        }
        return seventh;
    }

    // The assignment is in a nested block of the second `if`.
    Helper assignmentInANestedBlock() {
        if (other == null) {
            synchronized (this) { // proctor: expect
                if (other == null) {
                    try {
                        other = new Helper();
                    } catch (RuntimeException e) {
                        LOG.warning("failed");
                    }
                }
            }
        }
        return other;
    }

    // A second class, with a lazy field that has an annotation and no `volatile`.
    static class Nested {
        private static final Logger NESTED_LOG = Logger.getLogger("nested");
        @Deprecated
        private static Helper cached;

        static Helper get() {
            if (cached == null) {
                synchronized (Nested.class) { // proctor: expect
                    if (cached == null) {
                        cached = new Helper();
                    }
                }
            }
            return cached;
        }
    }
}

// A class in the same file, declared in the second place after the first: the field
// of this class is read, not the field of `Bad`.
class AlsoBad {
    private static final Logger LOG = Logger.getLogger("also");
    private Helper cache;

    Helper get() {
        if (cache == null) {
            synchronized (this) { // proctor: expect
                if (cache == null) {
                    cache = new Helper();
                }
            }
        }
        return cache;
    }
}
