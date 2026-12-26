// Code that C9 no-throw-ex must leave alone. This file is test data: it is not compiled.

using System;
using System.IO;
using System.Runtime.ExceptionServices;

public class Good
{
    private readonly ILog log;
    private Exception stored;

    public void BareRethrow(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            log.Warn(e.Message);
            throw;
        }
    }

    public void BareRethrowWithoutAName(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException)
        {
            throw;
        }
        catch
        {
            throw;
        }
    }

    public void WrapInANewException(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            throw new StoreException("delete failed", e);
        }
    }

    public void ThrowAnotherVariable(string path, Exception other)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            log.Warn(e.Message);
            throw other;
        }
    }

    public void ThrowAField(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            stored = e;
            throw stored;
        }
    }

    public void ThrowAPartOfTheVariable(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (AggregateException e)
        {
            throw e.InnerException;
        }
    }

    public void CaptureAndThrow(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            ExceptionDispatchInfo.Capture(e).Throw();
        }
    }

    public void ThrowTheNameOfAnotherCatch(string path, Exception e)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException io)
        {
            throw e;
        }
    }

    public void ThrowAParameterOutsideACatch(Exception e)
    {
        throw e;
    }

    public void ThrowTheNameAfterTheCatch(string path)
    {
        Exception e = null;
        try
        {
            File.Delete(path);
        }
        catch (IOException io)
        {
            e = io;
        }
        if (e != null)
        {
            throw e;
        }
    }

    public void ThrowFromTheTryOfACatch(string path, Exception e)
    {
        try
        {
            throw e;
        }
        catch (IOException)
        {
            throw;
        }
    }

    public void ThrowInALambdaInsideTheCatch(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            Action later = () => throw e;
            Action laterWithABlock = () =>
            {
                throw e;
            };
            Schedule(later, laterWithABlock);
        }
    }

    public void ThrowInAnAnonymousMethodInsideTheCatch(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            Action later = delegate
            {
                throw e;
            };
            Schedule(later);
        }
    }

    public void ThrowInALocalFunctionInsideTheCatch(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            void Later()
            {
                throw e;
            }
            Schedule(Later);
        }
    }

    public void TheWordsInACommentOrAString(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            // throw e;
            var text = "throw e;";
            log.Warn(text);
            throw;
        }
    }
}
