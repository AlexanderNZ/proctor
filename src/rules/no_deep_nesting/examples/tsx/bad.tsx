// X2 `no-deep-nesting`: each kind of block that adds a level, as the first block past the
// default limit of four. The finding starts at the block, so its keyword is on the marked line.

// `if` at level 5. The blocks inside it are not findings of their own.
function pay(order: Order): void {
  if (order.isOpen()) {
    for (const line of order.lines()) {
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
function aFor(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          for (let i = 0; i < 3; i++) { // proctor: expect
            order.alert();
          }
        }
      }
    }
  }
}

// `for … in` at level 5.
function aForIn(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          for (const key in order.tags) { // proctor: expect
            order.tag(key);
          }
        }
      }
    }
  }
}

// `for … of` at level 5.
function aForOf(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          for (const line of order.lines()) { // proctor: expect
            line.close();
          }
        }
      }
    }
  }
}

// `while` at level 5.
function aWhile(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          while (order.isBusy()) { // proctor: expect
            order.wait();
          }
        }
      }
    }
  }
}

// `do` at level 5.
function aDo(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          do { // proctor: expect
            order.wait();
          } while (order.isBusy());
        }
      }
    }
  }
}

// `switch` at level 5. Its `case` entries are no level of their own.
function aSwitch(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          switch (order.kind()) { // proctor: expect
            case "rush":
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

// `try` at level 5.
function aTry(order: Order): void {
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

// A `catch` body is at the level of its `try`, plus one: the `try` is level 4, so the `if` in
// its `catch` is the fifth.
function inACatch(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        try {
          order.alert();
        } catch (error) {
          if (order.isLate()) { // proctor: expect
            order.close();
          }
        }
      }
    }
  }
}

// An `else { if … }` has the `if` in a block of its own, and it is a real level: the fifth.
function elseBlock(order: Order): void {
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
function noBraces(order: Order): void {
  if (order.isOpen())
    if (order.isPaid())
      if (order.isShipped())
        if (order.isLate())
          if (order.isLost()) order.search(); // proctor: expect
}

// Two separate regions past the limit in one function give two findings.
function twoRegions(order: Order): void {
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
  for (const line of order.lines()) {
    while (line.hasMore()) {
      if (line.isTaxed()) {
        switch (line.kind()) {
          case "rush":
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

// An arrow function starts the count again, so its own fifth level is a finding.
const inAnArrow = (orders: Order[]): void => {
  orders.forEach((order) => {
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
};

// Code outside any function counts from 0: the fifth level at the top of a module.
if (config.isOpen()) {
  if (config.isPaid()) {
    if (config.isShipped()) {
      if (config.isLate()) {
        if (config.isLost()) { // proctor: expect
          config.search();
        }
      }
    }
  }
}

// A `namespace` body is code outside any function too.
namespace Billing {
  if (config.isOpen()) {
    if (config.isPaid()) {
      if (config.isShipped()) {
        if (config.isLate()) {
          for (const line of config.lines()) { // proctor: expect
            line.close();
          }
        }
      }
    }
  }
}

// In a component, the fifth level is a finding, and JSX around it adds none.
function Badge(props: Props) {
  if (props.open) {
    if (props.paid) {
      if (props.shipped) {
        if (props.late) {
          for (const line of props.lines) { // proctor: expect
            line.close();
          }
        }
      }
    }
  }
  return <span title={props.title}>{props.body}</span>;
}
