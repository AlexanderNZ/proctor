// Code that C16 no-return-null-collection must flag. Each flagged line ends with the expect marker.
// The finding starts at `return`, or at `=>` of an expression body, so the marker is on that line.
// This file is test data: it is not compiled.

using System.Collections.Generic;
using System.Threading.Tasks;

public class Bad
{
    // An array.
    public string[] AnArray() { return null; } // proctor: expect
    public int[][] AJaggedArray() { return null; } // proctor: expect
    public List<string>[] AnArrayOfLists() { return null; } // proctor: expect

    // The interfaces and the classes of the collections.
    public IEnumerable<int> AnEnumerable() { return null; } // proctor: expect
    public ICollection<int> ACollection() { return null; } // proctor: expect
    public IList<int> AnIList() { return null; } // proctor: expect
    public IReadOnlyCollection<int> AReadOnlyCollection() { return null; } // proctor: expect
    public IReadOnlyList<int> AReadOnlyList() { return null; } // proctor: expect
    public IDictionary<string, int> ADictionaryInterface() { return null; } // proctor: expect
    public IReadOnlyDictionary<string, int> AReadOnlyDictionary() { return null; } // proctor: expect
    public ISet<int> ASetInterface() { return null; } // proctor: expect
    public IReadOnlySet<int> AReadOnlySet() { return null; } // proctor: expect
    public List<int> AList() { return null; } // proctor: expect
    public Dictionary<string, int> ADictionary() { return null; } // proctor: expect
    public HashSet<int> AHashSet() { return null; } // proctor: expect
    public Queue<int> AQueue() { return null; } // proctor: expect
    public Stack<int> AStack() { return null; } // proctor: expect

    // With no type arguments, and with a namespace.
    public IEnumerable ANonGenericEnumerable() { return null; } // proctor: expect
    public System.Collections.Generic.List<int> AListWithItsNamespace() { return null; } // proctor: expect
    public global::System.Collections.Generic.IList<int> AnIListWithAnAlias() { return null; } // proctor: expect
    public global::IList<int> AnIListWithOnlyAnAlias() { return null; } // proctor: expect

    // A conditional with null as one of its branches.
    public List<int> AConditionalWithNullLast(bool found, List<int> items)
    {
        return found ? items : null; // proctor: expect
    }

    public List<int> AConditionalWithNullFirst(bool found, List<int> items)
    {
        return found ? null : items; // proctor: expect
    }

    // An expression body.
    public int[] AnExpressionBody() => null; // proctor: expect
    public List<int> AConditionalExpressionBody(bool found, List<int> items) => found ? items : null; // proctor: expect

    // A property: a getter with a block, a getter with an expression, and an expression body.
    public List<int> ABlockGetter
    {
        get { return null; } // proctor: expect
    }

    public List<int> AnExpressionGetter
    {
        get => null; // proctor: expect
    }

    public IReadOnlyList<int> APropertyWithAnExpressionBody => null; // proctor: expect

    // The same type, inside a task.
    public Task<List<int>> ATaskOfList() { return null; } // proctor: expect
    public ValueTask<int[]> AValueTaskOfArray() { return null; } // proctor: expect
    public System.Threading.Tasks.Task<IList<int>> ATaskWithItsNamespace() { return null; } // proctor: expect
    public async Task<IEnumerable<int>> AnAsyncTask() { return null; } // proctor: expect
    public Task<HashSet<int>> ATaskExpressionBody() => null; // proctor: expect

    // A local function is judged by its own type, and so is the method around it.
    public string ALocalFunctionInsideAMethodThatReturnsAString()
    {
        List<int> Local() { return null; } // proctor: expect
        return "";
    }

    // A return that is deep inside the method, but not inside a lambda or a local function.
    public List<int> AReturnInsideBlocks(int mode)
    {
        if (mode > 0)
        {
            try
            {
                return null; // proctor: expect
            }
            finally
            {
                mode = 0;
            }
        }

        switch (mode)
        {
            case 0:
                return null; // proctor: expect
            default:
                break;
        }

        return new List<int>();
    }

    // A method of a nested class is judged by its own type.
    public class Inner
    {
        public HashSet<string> Names() { return null; } // proctor: expect
    }
}
