// The TSX grammar reads the same classes. A JSX element sits beside them.
// A value that is set in its constructor and gives a new value for a change.
export class Money {
  private static counter = 0;

  constructor(
    readonly amount: number,
    readonly currency: string,
    private readonly scale: number = 2,
  ) {}

  withAmount(amount: number): Money {
    return new Money(amount, this.currency, this.scale);
  }

  equals(other: Money): boolean {
    return this.amount === other.amount && this.currency === other.currency;
  }
}

export class Weight {
  readonly grams: number = 0;
  private hidden: number = 1;
  protected guarded: number = 1;
  #secret: number = 1;
  static counter = 0;

  get label(): string {
    return "weight";
  }

  private set quiet(value: string) {}

  protected set guardedValue(value: string) {}

  #setSecret(value: number): void {}

  private setHidden(value: number): void {}

  protected setGuarded(value: number): void {}

  static setCounter(value: number): void {}

  static set shared(value: string) {}

  set(key: string): void {}

  setup(): void {}

  equals(other: Weight): boolean {
    return this.grams === other.grams;
  }
}

// Setters and no `equals` of its own: not a value.
export class Form {
  amount = 0;

  setAmount(amount: number): void {
    this.amount = amount;
  }
}

export class Child extends Weight {
  extra = 0;
}

// A class with no setter is not a finding when it has a property that cannot change.
export class Point {
  constructor(
    readonly x: number,
    public readonly y: number,
  ) {}

  equals(other: Point): boolean {
    return this.x === other.x;
  }
}

// An entity is compared by its identity, and its setters are its behaviour.
export class Customer {
  name = "";

  setName(name: string): void {
    this.name = name;
  }

  equals(other: Customer): boolean {
    if (!(other instanceof Customer)) return false;
    return this.id === other.id;
  }
}

export class Invoice {
  note = "";

  equals(other: Invoice): boolean {
    if (other === null || other === undefined) return false;
    if (other.constructor !== this.constructor) return false;
    return this.invoiceId === other.invoiceId;
  }
}

export class Ticket {
  note = "";

  equals(other: Ticket): boolean {
    return this.getTicketId() === other.getTicketId();
  }
}

export class Session {
  note = "";

  equals(other: Session): boolean {
    return this.userID.equals(other.userID);
  }
}

export class Visit {
  note = "";

  equals(other: Visit): boolean {
    return other._id == this._id;
  }
}

export class Booking {
  note = "";

  equals(other: Booking): boolean {
    if (typeof other !== "object") return false;
    return this.id !== other.id ? false : this.getId() === other.getId();
  }
}

// A class nested in a value class has no `equals`, so it is not a value, and the value class
// around it has no setter.
export class Order {
  readonly lines: number = 0;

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

// An object type is not a class.
export type Pair = { left: number; right: number };

export interface Shape {
  sides: number;
  setSides(sides: number): void;
}

export const view = (m: Money) => <span>{String(m)}</span>;
