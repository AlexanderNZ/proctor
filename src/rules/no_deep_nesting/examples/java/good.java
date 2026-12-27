// X2 `no-deep-nesting`: near misses. Nothing here is nested past the default limit of four by
// the rule's count.

import java.util.List;

public class Billing {

    // A block at exactly level 4 is at the limit, and the limit passes.
    void atTheLimit(Order order) {
        if (order.isOpen()) {
            for (Line line : order.lines()) {
                while (line.hasMore()) {
                    if (line.isValid()) {
                        line.close();
                    }
                }
            }
        }
    }

    // An `else if` chain of ten arms is one level. An `else` is the level of its `if`.
    int aChain(int code) {
        if (code == 0) {
            return 10;
        } else if (code == 1) {
            return 11;
        } else if (code == 2) {
            return 12;
        } else if (code == 3) {
            return 13;
        } else if (code == 4) {
            return 14;
        } else if (code == 5) {
            return 15;
        } else if (code == 6) {
            return 16;
        } else if (code == 7) {
            return 17;
        } else if (code == 8) {
            return 18;
        } else if (code == 9) {
            return 19;
        } else {
            return 20;
        }
    }

    // A `switch` with many `case` entries is one level, and each entry that holds an `if` is at
    // level 2.
    void entries(Order order) {
        switch (order.kind()) {
            case RUSH:
                if (order.isCold()) {
                    order.warm();
                }
                break;
            case SLOW:
                if (order.isCold()) {
                    order.warm();
                }
                break;
            case BULK:
                if (order.isCold()) {
                    order.warm();
                }
                break;
            default:
                break;
        }
    }

    // `synchronized`, a labelled statement, a bare block and `?:` are no level: with them
    // counted, the `if` would be level 5 or more.
    void blocksThatDoNotCount(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    synchronized (order) {
                        outer:
                        {
                            int days = order.isRush() ? (order.isCold() ? 1 : 2) : 3;
                            if (order.isLate()) {
                                order.alert(days);
                            }
                        }
                    }
                }
            }
        }
    }

    // A `catch` and a `finally` are at the level of their `try`.
    void tryLevels(Order order) {
        try {
            order.alert();
        } catch (IllegalStateException e) {
            if (order.isLate()) {
                order.close();
            }
        } finally {
            if (order.isOpen()) {
                order.close();
            }
        }
    }

    // A lambda starts the count at 0: its own body nests four levels, and the lambda stands at
    // level 4 of its method.
    void withALambda(Order order, List<Line> lines) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        lines.forEach(line -> {
                            if (line.isOpen()) {
                                if (line.isPaid()) {
                                    if (line.isShipped()) {
                                        if (line.isLate()) {
                                            line.alert();
                                        }
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }
    }

    // A local class starts the count at 0. Its field initialiser holds a `switch` expression, and
    // the class stands at level 4 of its method. Through a method the method's own restart would
    // hide the class's, so the nesting is in the initialiser.
    void withALocalClass(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        class Local {
                            int band = switch (Mode.current()) {
                                case FAST -> {
                                    if (Mode.isOpen()) {
                                        if (Mode.isPaid()) {
                                            if (Mode.isShipped()) {
                                                yield 1;
                                            }
                                        }
                                    }
                                    yield 0;
                                }
                                default -> 0;
                            };
                        }
                    }
                }
            }
        }
    }

    // An anonymous class starts the count at 0 as well.
    Object withAnAnonymousClass(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        return new Object() {
                            int band = switch (Mode.current()) {
                                case FAST -> {
                                    if (Mode.isOpen()) {
                                        if (Mode.isPaid()) {
                                            if (Mode.isShipped()) {
                                                yield 1;
                                            }
                                        }
                                    }
                                    yield 0;
                                }
                                default -> 0;
                            };
                        };
                    }
                }
            }
        }
        return null;
    }
}
