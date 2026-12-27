// The TSX grammar reads the same classes. A JSX element sits beside them.
// A class with its own `equals`: a property that can be written, a `set` accessor, a method
// named `set` and a capital letter, and a constructor parameter property without `readonly`
// are findings.
export class Money {
  amount: number = 0; // proctor: expect
  readonly scale: number = 2;
  private hidden: number = 1;
  protected guarded: number = 1;
  #secret: number = 1;
  static counter = 0;
  public currency?: string; // proctor: expect
  declare tag: string; // proctor: expect

  get label(): string {
    return "money";
  }

  set label(value: string) { // proctor: expect
    this.currency = value;
  }

  private set quiet(value: string) {}

  protected set guardedValue(value: string) {}

  static set shared(value: string) {}

  setAmount(amount: number): void { // proctor: expect
    this.amount = amount;
  }

  setup(): void {}

  set(key: string): void {}

  private setHidden(value: number): void {}

  protected setGuarded(value: number): void {}

  #setSecret(value: number): void {}

  static setCounter(value: number): void {}

  withAmount(amount: number): Money {
    return new Money();
  }

  equals(other: Money): boolean {
    if (!(other instanceof Money)) return false;
    return this.amount === other.amount;
  }
}

// A constructor parameter property is a field.
export class Weight {
  constructor(public grams: number, readonly scale: number, private hidden: number, public readonly kept: number) {} // proctor: expect

  equals(other: Weight): boolean {
    return this.grams === other.grams;
  }
}

export class Length {
  constructor(
    public millimetres: number, // proctor: expect
    public readonly centimetres: number,
    protected guarded: number,
    optional?: number,
    public metres?: number, // proctor: expect
  ) {}

  equals(other: Length): boolean {
    return this.millimetres === other.millimetres;
  }
}

// The three values whose `equals` the skip must not take for an entity's.
export class Compared {
  total = 0; // proctor: expect

  equals(other: Compared): boolean {
    if (this.total !== other.total) return false;
    return true;
  }
}

export class Helped {
  total = 0; // proctor: expect

  equals(other: Helped): boolean {
    return isEqual(this.props, other.props);
  }
}

export class Mixed {
  total = 0; // proctor: expect

  equals(other: Mixed): boolean {
    return this.id === other.id && this.total === other.total;
  }
}

export class Called {
  total = 0; // proctor: expect

  equals(other: Called): boolean {
    return this.id.equals(other.id) && this.total.equals(other.total);
  }
}

export class Plain {
  total = 0; // proctor: expect

  equals(other: Plain): boolean {
    return true;
  }
}

// A class nested in a value class is judged by its own equality.
export class Order {
  lines = 0; // proctor: expect

  equals(other: Order): boolean {
    return this.lines === other.lines;
  }

  builder() {
    class Builder {
      lines = 0;

      setLines(lines: number): void {
        this.lines = lines;
      }
    }
    return new Builder();
  }
}

export class Report {
  lines = 0;

  makeCell() {
    class Cell {
      value = 0; // proctor: expect

      equals(other: Cell): boolean {
        return this.value === other.value;
      }
    }
    return new Cell();
  }
}

export const view = (m: Money) => <span>{String(m)}</span>;
