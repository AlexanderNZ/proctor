package example.orders.domain;

import java.util.Arrays;
import java.util.Objects;

// A class with its own `equals`: a setter that is public, package-private or protected is a
// finding, and so is a field that can be written.
public class Money {
    private int amount;
    public String currency; // proctor: expect
    int scale; // proctor: expect
    protected int rounding; // proctor: expect
    private int hidden;
    final int fixed = 1;
    static int counter;

    public void setAmount(int amount) { // proctor: expect
        this.amount = amount;
    }

    void setScale(int scale) { // proctor: expect
        this.scale = scale;
    }

    protected void setRounding(int rounding) { // proctor: expect
        this.rounding = rounding;
    }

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

// An annotation of Lombok writes the equality, and the setters of a class that can change. The
// finding is at the annotation, and it is one, however many setters Lombok writes.
@Data // proctor: expect
public class Price {
    private int amount;
    private int scale;
}

@EqualsAndHashCode
@Setter // proctor: expect
public class Weight {
    private int grams;
}

@EqualsAndHashCode
public class Length {
    @Setter // proctor: expect
    private int millimetres;
    @Setter(AccessLevel.PRIVATE)
    private int hidden;
    @Setter(AccessLevel.NONE)
    private int none;
    @Setter
    private final int fixed = 1;
    @Setter
    private static int counter;
    @Setter(AccessLevel.PROTECTED) // proctor: expect
    private int guarded;
    public int centimetres; // proctor: expect
    public void setMetres(int metres) {} // proctor: expect
}

@EqualsAndHashCode
public class Height {
    public int centimetres; // proctor: expect
}

@EqualsAndHashCode(of = "currency")
public class Rate {
    public int percent; // proctor: expect
}

// A class whose hash code covers two id names is a composite key, which is a value.
public class LineKey {
    public long orderId; // proctor: expect
    public long lineId; // proctor: expect

    public void setOrderId(long orderId) { // proctor: expect
        this.orderId = orderId;
    }

    @Override
    public boolean equals(Object o) {
        LineKey that = (LineKey) o;
        return orderId == that.orderId && lineId == that.lineId;
    }

    @Override
    public int hashCode() {
        return Objects.hash(orderId, lineId);
    }
}

// An `equals` that compares an id name and something else is a value's.
public class Tagged {
    public void setTag(String tag) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        Tagged that = (Tagged) o;
        return Objects.equals(this.id, that.id) && tag.equals(that.tag);
    }
}

// An `equals` that calls a helper or a method of another name on both objects is read as a
// value's: the rule cannot know what the helper compares.
public class Digits {
    public void setDigits(int[] digits) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return Arrays.equals(digits, ((Digits) o).digits);
    }
}

public class Name {
    public void setText(String text) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return this.id.equalsIgnoreCase(((Name) o).id);
    }
}

public class Props {
    public void setProps(int props) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return isEqual(this.props, ((Props) o).props);
    }
}

// An `equals` that compares nothing the list knows is read as a value's.
public class Always {
    public void setAny(int any) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return true;
    }
}

// A hash code that is not of one id name, and an `equals` of id names: the hash code decides.
public class Id2 {
    public void setAny(int any) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return id == ((Id2) o).id;
    }

    @Override
    public int hashCode() {
        return Objects.hash(id) + 1;
    }
}

public class Fixed {
    public void setAny(int any) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return amount == ((Fixed) o).amount;
    }

    @Override
    public int hashCode() {
        return 31;
    }
}

// A class nested in a value class is judged by its own equality. The value class around it
// is a finding for its own setter, and the builder is not a finding.
public class Order {
    public void setLines(int lines) {} // proctor: expect

    @Override
    public boolean equals(Object o) {
        return lines == ((Order) o).lines;
    }

    static class Builder {
        public int lines;

        public void setLines(int lines) {
            this.lines = lines;
        }
    }
}

// The nested class has equality of its own, and the class around it has none.
public class Report {
    public int lines;

    public void setLines(int lines) {}

    static class Cell {
        public int value; // proctor: expect

        @Override
        public boolean equals(Object o) {
            return value == ((Cell) o).value;
        }
    }
}
