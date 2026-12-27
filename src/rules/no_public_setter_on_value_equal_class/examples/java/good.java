package example.orders.domain;

import java.util.Objects;

// A value that is set in its constructor and gives a new value for a change.
public final class Money {
    private final int amount;
    private final String currency;
    static int counter;

    public Money(int amount, String currency) {
        this.amount = amount;
        this.currency = currency;
    }

    public Money withAmount(int amount) {
        return new Money(amount, currency);
    }

    // A private setter is the class's own business.
    private void setCurrency(String currency) {}

    public void set(int value) {}

    public void setup() {}

    public void settle() {}

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof Money)) return false;
        Money other = (Money) o;
        return amount == other.amount && Objects.equals(currency, other.currency);
    }

    @Override
    public int hashCode() {
        return Objects.hash(amount, currency);
    }
}

// Setters and no equality of its own: not a value.
public class Form {
    public int amount;

    public void setAmount(int amount) {
        this.amount = amount;
    }
}

public class Child extends Money {
    public int extra;
}

// A record has no setter and no writable field.
public record Point(int x, int y) {
    @Override
    public boolean equals(Object o) {
        return o instanceof Point p && p.x == x;
    }
}

public enum Status {
    OPEN;

    private int count;

    public void setCount(int count) {
        this.count = count;
    }
}

public interface Shape {
    int sides = 3;

    void setSides(int sides);
}

// Lombok: `@Value` makes every field final.
@Value
public class Weight {
    int grams;
}

@Data
public class Frozen {
    private final int grams;
    private static int counter;
}

@Setter(AccessLevel.PRIVATE)
@EqualsAndHashCode
public class Quiet {
    private int grams;
}

@Setter(AccessLevel.NONE)
@EqualsAndHashCode
public class Silent {
    private int grams;
}

// An entity is compared by its identity, and its setters are its behaviour.
@Data
@EqualsAndHashCode(of = "id")
public class Customer {
    private long id;
    private String name;
}

@EqualsAndHashCode(onlyExplicitlyIncluded = true)
public class Account {
    @EqualsAndHashCode.Include
    private long accountId;
    private String owner;

    public void setOwner(String owner) {
        this.owner = owner;
    }
}

public class Invoice {
    public String note;

    public void setNote(String note) {
        this.note = note;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (o == null || getClass() != o.getClass()) return false;
        Invoice that = (Invoice) o;
        return Objects.equals(invoiceId, that.invoiceId);
    }

    @Override
    public int hashCode() {
        return invoiceId != null ? invoiceId.hashCode() : 0;
    }
}

public class Ticket {
    public String note;

    @Override
    public boolean equals(Object o) {
        if (!(o instanceof Ticket)) return false;
        return this.id.equals(((Ticket) o).id);
    }

    @Override
    public int hashCode() {
        return getClass().hashCode();
    }
}

public class Session {
    public String note;

    @Override
    public boolean equals(Object o) {
        Session that = (Session) o;
        return this.userID == that.userID;
    }

    @Override
    public int hashCode() {
        return 31;
    }
}

public class Visit {
    public String note;

    @Override
    public boolean equals(Object o) {
        return ((Visit) o)._id == this._id;
    }

    @Override
    public int hashCode() {
        return Objects.hashCode(_id);
    }
}

public class Booking {
    public String note;

    @Override
    public boolean equals(Object o) {
        return that(o).getId().equals(getId());
    }

    @Override
    public int hashCode() {
        return this.getId().hashCode();
    }
}

// With no hash code, an `equals` of one id name decides.
public class Receipt {
    public String note;

    @Override
    public boolean equals(Object o) {
        return Objects.equals(this.ID, ((Receipt) o).ID);
    }
}

public class Parcel {
    public String note;

    @Override
    public boolean equals(Object o) {
        if (!(o instanceof Parcel)) {
            return false;
        }
        return id == ((Parcel) o).id;
    }
}
