// X2 `no-deep-nesting`: each kind of block that adds a level, as the first block past the
// default limit of four. The finding starts at the block, so its keyword is on the marked line.

import java.util.List;

public class Billing {

    // `if` at level 5. The blocks inside it are not findings of their own.
    void pay(Order order) {
        if (order.isOpen()) {
            for (Line line : order.lines()) {
                if (line.isTaxed()) {
                    while (line.hasMore()) {
                        if (line.isValid()) { // proctor: expect
                            if (line.isLarge()) {
                                if (line.isSplit()) {
                                    line.close();
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // `for` at level 5.
    void aFor(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        for (int i = 0; i < 3; i++) { // proctor: expect
                            order.alert();
                        }
                    }
                }
            }
        }
    }

    // An enhanced `for` at level 5.
    void anEnhancedFor(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        for (Line line : order.lines()) { // proctor: expect
                            line.close();
                        }
                    }
                }
            }
        }
    }

    // `while` at level 5.
    void aWhile(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        while (order.isBusy()) { // proctor: expect
                            order.waitFor();
                        }
                    }
                }
            }
        }
    }

    // `do` at level 5.
    void aDo(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        do { // proctor: expect
                            order.waitFor();
                        } while (order.isBusy());
                    }
                }
            }
        }
    }

    // A `switch` statement at level 5. Its `case` entries are no level of their own.
    void aSwitch(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        switch (order.kind()) { // proctor: expect
                            case RUSH:
                                if (order.isCold()) {
                                    order.warm();
                                }
                                break;
                            default:
                                break;
                        }
                    }
                }
            }
        }
    }

    // A `switch` expression at level 5: its grammar node is the one of the statement.
    int aSwitchExpression(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        return switch (order.kind()) { // proctor: expect
                            case RUSH -> 1;
                            default -> 2;
                        };
                    }
                }
            }
        }
        return 0;
    }

    // `try` at level 5.
    void aTry(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        try { // proctor: expect
                            order.alert();
                        } finally {
                            order.close();
                        }
                    }
                }
            }
        }
    }

    // `try` with resources at level 5.
    void aTryWithResources(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        try (Channel channel = order.open()) { // proctor: expect
                            channel.send();
                        }
                    }
                }
            }
        }
    }

    // A `catch` body is at the level of its `try`, plus one: the `try` is level 4, so the `if` in
    // its `catch` is the fifth.
    void inACatch(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    try {
                        order.alert();
                    } catch (IllegalStateException e) {
                        if (order.isLate()) { // proctor: expect
                            order.close();
                        }
                    }
                }
            }
        }
    }

    // An `else { if … }` has the `if` in a block of its own, and it is a real level: the fifth.
    void elseBlock(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        order.alert();
                    } else {
                        if (order.isLost()) { // proctor: expect
                            order.search();
                        }
                    }
                }
            }
        }
    }

    // A one-line `if` with no braces is a level as well: the layout does not count.
    void noBraces(Order order) {
        if (order.isOpen())
            if (order.isPaid())
                if (order.isShipped())
                    if (order.isLate())
                        if (order.isLost()) order.search(); // proctor: expect
    }

    // Two separate regions past the limit in one method give two findings.
    void twoRegions(Order order) {
        if (order.isOpen()) {
            if (order.isPaid()) {
                if (order.isShipped()) {
                    if (order.isLate()) {
                        if (order.isLost()) { // proctor: expect
                            order.search();
                        }
                    }
                }
            }
        }
        for (Line line : order.lines()) {
            while (line.hasMore()) {
                if (line.isTaxed()) {
                    switch (line.kind()) {
                        case RUSH:
                            if (line.isCold()) { // proctor: expect
                                line.warm();
                            }
                            break;
                        default:
                            break;
                    }
                }
            }
        }
    }

    // A lambda starts the count again, so its own fifth level is a finding.
    void inALambda(List<Order> orders) {
        orders.forEach(order -> {
            if (order.isOpen()) {
                if (order.isPaid()) {
                    if (order.isShipped()) {
                        if (order.isLate()) {
                            if (order.isLost()) { // proctor: expect
                                order.search();
                            }
                        }
                    }
                }
            }
        });
    }

    // Code outside any method counts from 0: the fifth level of a `switch` expression in a field
    // initialiser. The `switch` is the first level.
    int band = switch (Mode.current()) {
        case FAST -> {
            if (Mode.isOpen()) {
                if (Mode.isPaid()) {
                    if (Mode.isShipped()) {
                        if (Mode.isLate()) { // proctor: expect
                            yield 1;
                        }
                    }
                }
            }
            yield 0;
        }
        default -> 0;
    };
}
