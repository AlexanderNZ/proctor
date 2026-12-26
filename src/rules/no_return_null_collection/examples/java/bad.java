// Code that C16 no-return-null-collection must flag. Each flagged line ends with the expect marker.
// The finding starts at `return`, so the marker is on the line of `return`.
// This file is test data: it is not compiled.

import java.util.*;
import java.util.concurrent.*;
import java.util.stream.Stream;

public class Bad {
    // An array.
    String[] anArray() { return null; } // proctor: expect
    int[][] aGridOfInts() { return null; } // proctor: expect

    // Optional and Stream.
    Optional<String> anOptional() { return null; } // proctor: expect
    OptionalInt anOptionalInt() { return null; } // proctor: expect
    OptionalLong anOptionalLong() { return null; } // proctor: expect
    OptionalDouble anOptionalDouble() { return null; } // proctor: expect
    Stream<String> aStream() { return null; } // proctor: expect

    // The interfaces of the collections.
    Collection<String> aCollection() { return null; } // proctor: expect
    Iterable<String> anIterable() { return null; } // proctor: expect
    List<String> aList() { return null; } // proctor: expect
    Set<String> aSet() { return null; } // proctor: expect
    SortedSet<String> aSortedSet() { return null; } // proctor: expect
    NavigableSet<String> aNavigableSet() { return null; } // proctor: expect
    Map<String, Integer> aMap() { return null; } // proctor: expect
    SortedMap<String, Integer> aSortedMap() { return null; } // proctor: expect
    NavigableMap<String, Integer> aNavigableMap() { return null; } // proctor: expect
    Queue<String> aQueue() { return null; } // proctor: expect
    Deque<String> aDeque() { return null; } // proctor: expect

    // The classes of the JDK.
    ArrayList<String> anArrayList() { return null; } // proctor: expect
    LinkedList<String> aLinkedList() { return null; } // proctor: expect
    HashSet<String> aHashSet() { return null; } // proctor: expect
    LinkedHashSet<String> aLinkedHashSet() { return null; } // proctor: expect
    TreeSet<String> aTreeSet() { return null; } // proctor: expect
    HashMap<String, Integer> aHashMap() { return null; } // proctor: expect
    LinkedHashMap<String, Integer> aLinkedHashMap() { return null; } // proctor: expect
    TreeMap<String, Integer> aTreeMap() { return null; } // proctor: expect

    // With no type arguments, and with a package.
    List aRawList() { return null; } // proctor: expect
    java.util.List<String> aListWithItsPackage() { return null; } // proctor: expect
    java.util.Map<String, Integer> aMapWithItsPackage() { return null; } // proctor: expect
    java.util.Optional aRawOptionalWithItsPackage() { return null; } // proctor: expect

    // Modifiers, annotations that are not about null, and type parameters.
    @Override
    public List<String> anOverride() { return null; } // proctor: expect

    @Deprecated
    public static <T> List<T> aGenericMethod(T item) { return null; } // proctor: expect

    // A conditional with null as one of its branches.
    List<String> aConditionalWithNullLast(boolean found, List<String> items) {
        return found ? items : null; // proctor: expect
    }

    List<String> aConditionalWithNullFirst(boolean found, List<String> items) {
        return found ? null : items; // proctor: expect
    }

    // The same type, inside a promise.
    CompletableFuture<List<String>> aFutureOfList() { return null; } // proctor: expect
    CompletionStage<Set<String>> aStageOfSet() { return null; } // proctor: expect
    CompletableFuture<String[]> aFutureOfArray() { return null; } // proctor: expect
    CompletableFuture<Optional<String>> aFutureOfOptional() { return null; } // proctor: expect
    java.util.concurrent.CompletableFuture<Map<String, Integer>> aFutureWithItsPackage() { return null; } // proctor: expect

    // A return that is deep inside the method, but not inside a lambda or a class.
    List<String> aReturnInsideBlocks(int mode) {
        if (mode > 0) {
            try {
                return null; // proctor: expect
            } finally {
                mode = 0;
            }
        }
        switch (mode) {
            case 0:
                return null; // proctor: expect
            default:
                break;
        }
        return Collections.emptyList();
    }

    // A return that a lambda or an anonymous class holds belongs to that function. A lambda has no
    // declared type, so it is never judged. The method of an anonymous class is judged by its own
    // type, and the second one holds a return of its own.
    List<String> aMethodWithAnAnonymousClass() {
        Object helper = new Object() {
            List<String> inner() { return null; } // proctor: expect
        };
        Runnable quiet = () -> { return; };
        return Collections.emptyList();
    }

    // A method of a nested class is judged by its own type.
    static class Inner {
        Set<String> names() { return null; } // proctor: expect
    }

    // An interface with a default method.
    interface Source {
        default List<String> rows() { return null; } // proctor: expect
    }
}
