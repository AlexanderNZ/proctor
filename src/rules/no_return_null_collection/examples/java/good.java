// Code that C16 no-return-null-collection must not flag: the near misses of each form. The file
// holds no marker, so a finding anywhere is a failure.
// This file is test data: it is not compiled.

import java.util.*;
import java.util.concurrent.*;
import java.util.function.Supplier;

public class Good {
    // A declared "none": the type says the caller must check.
    @Nullable
    List<String> nullableOnItsOwnLine() { return null; }

    @Nullable List<String> nullableBeforeTheType() { return null; }

    public @Nullable List<String> nullableAfterAModifier() { return null; }

    @javax.annotation.Nullable
    Set<String> nullableWithItsPackage() { return null; }

    @org.jetbrains.annotations.Nullable String[] nullableArray() { return null; }

    @CheckForNull
    Map<String, Integer> checkForNull() { return null; }

    @Nullable Optional<String> nullableOptional() { return null; }

    CompletableFuture<@Nullable List<String>> nullableInsideAFuture() { return null; }

    // A return type that is not in the table, or that only starts like one that is.
    Map.Entry<String, Integer> anEntry() { return null; }
    User aUser() { return null; }
    String aString() { return null; }
    Object anObject() { return null; }
    ListNode<String> aListNode() { return null; }
    Setter aSetter() { return null; }
    Mapper<String> aMapper() { return null; }
    Queues someQueues() { return null; }
    OptionalThing anOptionalThing() { return null; }
    MyList<String> aListOfItsOwn() { return null; }
    ImmutableList<String> aGuavaList() { return null; }
    Future<List<String>> aPlainFuture() { return null; }
    Supplier<List<String>> aSupplier() { return null; }
    Foo<List<String>> aFooOfList() { return null; }
    CompletableFuture<String> aFutureOfString() { return null; }
    CompletableFuture<User> aFutureOfUser() { return null; }
    CompletableFuture<Void> aFutureOfVoid() { return null; }

    // A method that returns an empty collection, or throws.
    List<String> empty() { return Collections.emptyList(); }
    List<String> ofNothing() { return List.of(); }
    Set<String> aFreshSet() { return new HashSet<>(); }
    String[] noStrings() { return new String[0]; }
    Optional<String> noString() { return Optional.empty(); }
    List<String> throwing() { throw new IllegalStateException("none"); }
    List<String> aConditionWithNoNull(boolean found, List<String> items) {
        return found ? items : Collections.emptyList();
    }

    // A return that is not a null: a variable that was null, which V1 misses by design, and a
    // bare return in a method that returns nothing.
    List<String> throughAVariable(boolean found) {
        List<String> result = null;
        if (found) {
            result = new ArrayList<>();
        }
        return result;
    }

    void returnsNothing() { return; }

    // A null that a lambda or an anonymous class returns, inside a method that returns a
    // collection: the return belongs to the lambda or to the class, not to the method.
    List<String> aLambdaInside() {
        Supplier<String> none = () -> { return null; };
        Runnable quiet = () -> { return; };
        return Collections.emptyList();
    }

    List<String> anAnonymousClassInside() {
        Object helper = new Object() {
            String name() { return null; }
            User owner() { return null; }
        };
        return Collections.emptyList();
    }

    // A nested class whose method has its own type.
    List<String> aLocalClassInside() {
        class Local {
            User find() { return null; }
        }
        return Collections.emptyList();
    }

    // A constructor, and a method that returns a primitive.
    Good() { return; }
    int count() { return 0; }

    // A comment or a string that holds the words of the rule gives no finding:
    // List<String> notReally() { return null; }
    String text = "List<String> notReally() { return null; }";
}
