// Code that C16 no-return-null-collection must not flag: the near misses of each form. The file
// holds no marker, so a finding anywhere is a failure.
// This file is test data: it is not compiled.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

public class Good
{
    // A declared "none": the type says the caller must check.
    public List<int>? ANullableList() { return null; }
    public int[]? ANullableArray() { return null; }
    public IEnumerable<int>? ANullableEnumerable() => null;
    public Task<List<int>?> ATaskOfNullableList() { return null; }
    public Task<List<int>>? ANullableTask() { return null; }
    public ValueTask<int[]?> AValueTaskOfNullableArray() { return null; }
    public List<int>? ANullableProperty { get { return null; } }
    public List<int>? ANullableExpressionProperty => null;

    // An attribute that says "none".
    [CanBeNull]
    public List<int> WithCanBeNull() { return null; }

    [return: MaybeNull]
    public IList<int> WithMaybeNull() { return null; }

    [JetBrains.Annotations.CanBeNull]
    public int[] WithAnAttributeWithItsNamespace() { return null; }

    // A return type that is not in the table, or that only starts like one that is.
    public string AString() { return null; }
    public Order AnOrder() { return null; }
    public Task ATask() { return null; }
    public Task<string> ATaskOfString() { return null; }
    public Task<Order> ATaskOfAnOrder() { return null; }
    public Lazy<List<int>> ALazyList() { return null; }
    public ListNode<int> AListNode() { return null; }
    public Queues SomeQueues() { return null; }
    public MyList<int> AListOfItsOwn() { return null; }
    public ImmutableList<int> AnImmutableList() { return null; }
    public IAsyncEnumerable<int> AnAsyncEnumerable() { return null; }
    public Foo<List<int>> AFooOfList() { return null; }

    // A method that returns an empty collection, or throws.
    public List<int> Empty() { return new List<int>(); }
    public int[] NoInts() => Array.Empty<int>();
    public IEnumerable<int> NoneToEnumerate() { return Enumerable.Empty<int>(); }
    public IList<int> Throwing() { throw new InvalidOperationException("none"); }
    public List<int> AConditionWithNoNull(bool found, List<int> items)
    {
        return found ? items : new List<int>();
    }

    public async Task<List<int>> AnAsyncList() { return new List<int>(); }

    // A return that is not a null: a variable that was null, and default, which V1 misses by
    // design, and a bare return in a method that returns nothing.
    public List<int> ThroughAVariable(bool found)
    {
        List<int> result = null;
        if (found)
        {
            result = new List<int>();
        }

        return result;
    }

    public List<int> ADefault() { return default; }

    public void ReturnsNothing() { return; }

    // An iterator returns no value with `return`: `yield return null` is an element.
    public IEnumerable<string> AnIterator()
    {
        yield return null;
    }

    // A null that a lambda, an anonymous method or a local function returns, inside a method that
    // returns a collection: the return belongs to that function, not to the method.
    public List<int> ALambdaInside()
    {
        Func<string> none = () => null;
        Func<string> noneWithABlock = () => { return null; };
        return new List<int>();
    }

    public List<int> AnAnonymousMethodInside()
    {
        Func<string> none = delegate { return null; };
        return new List<int>();
    }

    public List<int> ALocalFunctionInside()
    {
        string Name() { return null; }
        Order Owner() => null;
        return new List<int>();
    }

    // Properties and indexers of another type.
    public string AStringProperty { get { return null; } }
    public Order AnOrderProperty => null;

    // A constructor.
    public Good() { return; }

    // A comment or a string that holds the words of the rule gives no finding:
    // public List<int> NotReally() { return null; }
    private string text = "public List<int> NotReally() { return null; }";
}
