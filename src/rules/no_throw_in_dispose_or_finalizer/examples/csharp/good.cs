// Code that C10 no-throw-in-dispose-or-finalizer must leave alone. This file is test data: it is
// not compiled.

using System;
using System.IO;
using System.Threading;
using System.Threading.Tasks;

public class CatchesInsideDispose : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            stream.Flush();
            throw new IOException("flush failed");
        }
        catch (IOException e)
        {
            Record(e);
        }
    }
}

public class CatchesInsideTheFlagForm : IDisposable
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
            try
            {
                if (stream == null)
                {
                    throw new InvalidOperationException("no stream");
                }
                stream.Flush();
            }
            catch (Exception e)
            {
                Record(e);
            }
        }
    }
}

public class CatchesInsideDisposeAsync : IAsyncDisposable
{
    private Stream stream;

    public async ValueTask DisposeAsync()
    {
        try
        {
            await stream.FlushAsync();
            throw new IOException("flush failed");
        }
        catch (IOException e)
        {
            Record(e);
        }
    }
}

public class CatchesInsideAFinalizer
{
    private IntPtr handle;

    ~CatchesInsideAFinalizer()
    {
        try
        {
            Release(handle);
            throw new InvalidOperationException("released");
        }
        catch
        {
            Record(null);
        }
    }
}

public class CatchesInsideAnExplicitImplementation : IDisposable
{
    void IDisposable.Dispose()
    {
        try
        {
            throw new NotSupportedException();
        }
        catch (NotSupportedException)
        {
        }
    }
}

public class ThrowsInsideAnOuterTryWithACatch : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            try
            {
                stream.Flush();
            }
            catch (IOException)
            {
                throw;
            }
        }
        catch (IOException e)
        {
            Record(e);
        }
    }
}

public class ThrowsInATryWithACatchAndAFinally : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        try
        {
            throw new IOException("flush failed");
        }
        catch (IOException e)
        {
            Record(e);
        }
        finally
        {
            stream.Close();
        }
    }
}

public class ThrowsInALambdaInDispose : IDisposable
{
    public void Dispose()
    {
        Action later = () => throw new NotSupportedException();
        Func<int> value = () =>
        {
            throw new NotSupportedException();
        };
        Action anonymous = delegate
        {
            throw new NotSupportedException();
        };
        Action Later() => () => throw new NotSupportedException();
        Record(later, value, anonymous, Later);
    }
}

public class ThrowsInALocalFunctionInDispose : IDisposable
{
    public void Dispose()
    {
        void Fail()
        {
            throw new NotSupportedException();
        }

        int Value() => throw new NotSupportedException();
        Record(Fail, Value);
    }
}

public class ThrowsInALambdaInAFinalizer
{
    ~ThrowsInALambdaInAFinalizer()
    {
        Action later = () => throw new NotSupportedException();
        Record(later);
    }
}

public class ThrowsInOtherMembers : IDisposable
{
    private Stream stream;
    private bool disposed;

    public ThrowsInOtherMembers(Stream stream)
    {
        this.stream = stream ?? throw new ArgumentNullException(nameof(stream));
    }

    public void Run()
    {
        if (disposed)
        {
            throw new ObjectDisposedException("stream");
        }
    }

    public void Close()
    {
        throw new NotSupportedException();
    }

    public int Length
    {
        get
        {
            throw new NotSupportedException();
        }
    }

    public void Dispose()
    {
        disposed = true;
    }

    public void Dispose(int how)
    {
        throw new NotSupportedException();
    }

    public void Dispose(bool disposing, bool again)
    {
        throw new NotSupportedException();
    }

    public void Dispose(string reason)
    {
        throw new NotSupportedException();
    }

    public Task DisposeAsync(CancellationToken token)
    {
        throw new NotSupportedException();
    }

    public static ThrowsInOtherMembers Open(string path)
    {
        throw new FileNotFoundException(path);
    }
}

public class DisposeWithNoThrow : IDisposable
{
    private Stream stream;

    public void Dispose()
    {
        if (stream == null)
        {
            return;
        }
        stream.Dispose();
    }

    ~DisposeWithNoThrow()
    {
        Dispose();
    }
}
