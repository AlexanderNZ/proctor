// X2 `no-deep-nesting`: near misses. Nothing here is nested past the default limit of four by
// the rule's count.

// A block at exactly level 4 is at the limit, and the limit passes.
function atTheLimit(order: Order): void {
  if (order.isOpen()) {
    for (const line of order.lines()) {
      while (line.hasMore()) {
        if (line.isValid()) {
          line.close();
        }
      }
    }
  }
}

// An `else if` chain of ten arms is one level. An `else` is the level of its `if`.
function aChain(code: number): number {
  if (code === 0) {
    return 10;
  } else if (code === 1) {
    return 11;
  } else if (code === 2) {
    return 12;
  } else if (code === 3) {
    return 13;
  } else if (code === 4) {
    return 14;
  } else if (code === 5) {
    return 15;
  } else if (code === 6) {
    return 16;
  } else if (code === 7) {
    return 17;
  } else if (code === 8) {
    return 18;
  } else if (code === 9) {
    return 19;
  } else {
    return 20;
  }
}

// A `switch` with many `case` entries is one level, and each entry that holds an `if` is at
// level 2.
function entries(order: Order): void {
  switch (order.kind()) {
    case "rush":
      if (order.isCold()) {
        order.warm();
      }
      break;
    case "slow":
      if (order.isCold()) {
        order.warm();
      }
      break;
    case "bulk":
      if (order.isCold()) {
        order.warm();
      }
      break;
    default:
      break;
  }
}

// A bare block, `?:`, `&&` and `?.` are no level: with the block counted, the `if` would be
// level 5.
function blocksThatDoNotCount(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        {
          const days = order.isRush() ? (order.isCold() ? 1 : 2) : 3;
          if (order.isLate() && order.owner?.isActive()) {
            order.alert(days);
          }
        }
      }
    }
  }
}

// A `catch` and a `finally` are at the level of their `try`.
function tryLevels(order: Order): void {
  try {
    order.alert();
  } catch (error) {
    if (order.isLate()) {
      order.close();
    }
  } finally {
    if (order.isOpen()) {
      order.close();
    }
  }
}

// A function declaration starts the count at 0: its own body nests four levels, and it stands
// at level 4 of its function.
function withAFunction(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          function inner(line: Line): void {
            if (line.isOpen()) {
              if (line.isPaid()) {
                if (line.isShipped()) {
                  if (line.isLate()) {
                    line.alert();
                  }
                }
              }
            }
          }
          inner(order.first());
        }
      }
    }
  }
}

// An arrow function starts the count at 0.
function withAnArrow(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          order.lines().forEach((line) => {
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

// A function expression starts the count at 0.
function withAFunctionExpression(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          order.lines().forEach(function (line) {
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

// A generator starts the count at 0, as an expression and as a declaration.
function withGenerators(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          const lines = function* (line: Line) {
            if (line.isOpen()) {
              if (line.isPaid()) {
                if (line.isShipped()) {
                  if (line.isLate()) {
                    yield line;
                  }
                }
              }
            }
          };
          function* nights(line: Line) {
            if (line.isOpen()) {
              if (line.isPaid()) {
                if (line.isShipped()) {
                  if (line.isLate()) {
                    yield line;
                  }
                }
              }
            }
          }
          order.use(lines, nights);
        }
      }
    }
  }
}

// A method of an object literal starts the count at 0.
function withAMethod(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          order.use({
            check(line: Line): void {
              if (line.isOpen()) {
                if (line.isPaid()) {
                  if (line.isShipped()) {
                    if (line.isLate()) {
                      line.alert();
                    }
                  }
                }
              }
            },
          });
        }
      }
    }
  }
}

// A `static` block of a class starts the count at 0.
function withAStaticBlock(order: Order): void {
  if (order.isOpen()) {
    if (order.isPaid()) {
      if (order.isShipped()) {
        if (order.isLate()) {
          class Local {
            static {
              if (Mode.isOpen()) {
                if (Mode.isPaid()) {
                  if (Mode.isShipped()) {
                    if (Mode.isLate()) {
                      Mode.alert();
                    }
                  }
                }
              }
            }
          }
          order.use(Local);
        }
      }
    }
  }
}

// JSX is no level: elements nested six deep, with `&&` and `?:`, at level 4 of a component.
function Badge(props: Props) {
  if (props.open) {
    if (props.paid) {
      if (props.shipped) {
        if (props.late) {
          return (
            <div>
              <ul>
                <li>
                  <span>
                    <b>{props.late && props.owner ? <i>{props.title}</i> : null}</b>
                  </span>
                </li>
              </ul>
            </div>
          );
        }
      }
    }
  }
  return null;
}
