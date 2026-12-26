// Code that C10 no-throw-in-dispose-or-finalizer must flag. Each flagged line ends with the expect
// marker. The finding starts at `throw`, so the marker is on the line of `throw`.
// This file is test data: it is not compiled.

using System;
using System.IO;
using System.Threading.Tasks;

public class ThrowsInDispose : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        if (stream == null)
        {
            throw new InvalidOperationException("no stream"); // proctor: expect
        }
        stream.Dispose();
    }
}

public class ThrowsInDisposeWithAFlag : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        Dispose(true);
    }

    protected virtual void Dispose(bool disposing)
    {
        if (disposing)
        {
            stream.Flush();
            throw new IOException("flush failed"); // proctor: expect
        }
    }
}

public class ThrowsInDisposeAsync : IAsyncDisposable
{
    private Stream stream;

    public async ValueTask DisposeAsync()
    {
        await stream.FlushAsync();
        throw new IOException("flush failed"); // proctor: expect
    }
}

public class ThrowsInAnExplicitImplementation : IDisposable, IAsyncDisposable
{
    void IDisposable.Dispose()
    {
        throw new NotSupportedException(); // proctor: expect
    }

    ValueTask IAsyncDisposable.DisposeAsync()
    {
        throw new NotSupportedException(); // proctor: expect
    }
}

public class ThrowsInAFinalizer
{
    private IntPtr handle;

    ~ThrowsInAFinalizer()
    {
        if (handle == IntPtr.Zero)
        {
            throw new InvalidOperationException("no handle"); // proctor: expect
        }
    }
}

public class ThrowsFromAnExpression : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        var local = stream ?? throw new ObjectDisposedException("stream"); // proctor: expect
        local.Dispose();
    }
}

public class ThrowsFromAnExpressionBody : IDisposable
{
    public void Dispose() => throw new NotSupportedException(); // proctor: expect
}

public class ThrowsFromAFinalizerWithAnExpressionBody
{
    ~ThrowsFromAFinalizerWithAnExpressionBody() => throw new NotSupportedException(); // proctor: expect
}

public class RethrowsInACatch : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            stream.Flush();
        }
        catch (IOException)
        {
            throw; // proctor: expect
        }
    }
}

public class WrapsInACatch : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            stream.Flush();
        }
        catch (IOException e)
        {
            throw new InvalidOperationException("flush failed", e); // proctor: expect
        }
    }
}

public class ThrowsInAFinally : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            stream.Flush();
        }
        catch (IOException)
        {
            Record();
        }
        finally
        {
            throw new InvalidOperationException("closing"); // proctor: expect
        }
    }
}

public class ThrowsInATryThatOnlyHasAFinally : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            throw new IOException("flush failed"); // proctor: expect
        }
        finally
        {
            stream.Close();
        }
    }
}

public class ThrowsAfterTheTry : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            stream.Flush();
        }
        catch (IOException)
        {
            Record();
        }
        throw new InvalidOperationException("done"); // proctor: expect
    }
}

public class ThrowsInTheCatchOfAnInnerTry : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            stream.Flush();
        }
        catch (IOException)
        {
            try
            {
                stream.Close();
            }
            catch (ObjectDisposedException)
            {
                throw; // proctor: expect
            }
        }
    }
}

public class ThrowsInAFinalizerFinally
{
    private IntPtr handle;

    ~ThrowsInAFinalizerFinally()
    {
        try
        {
            Release(handle);
        }
        finally
        {
            throw new InvalidOperationException("released"); // proctor: expect
        }
    }
}

public class ThrowsNextToALambda : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        Action later = () => throw new NotSupportedException();
        later();
        throw new InvalidOperationException("after the lambda"); // proctor: expect
    }
}

public class ThrowsInAGenericType<T> : IDisposable
{
    private T value;

    public void Dispose()
    {
        if (value == null)
        {
            throw new ArgumentNullException(nameof(value)); // proctor: expect
        }
    }
}

public class ThrowsInAnAsyncDisposeWithAnExpression : IAsyncDisposable
{
    private Stream stream;

    public ValueTask DisposeAsync() => stream == null ? throw new InvalidOperationException() : stream.DisposeAsync(); // proctor: expect
}
