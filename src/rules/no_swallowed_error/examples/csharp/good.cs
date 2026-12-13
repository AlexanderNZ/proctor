// Code that R1 no-swallowed-error must leave alone. This file is test data: it
// is not compiled.

using System;
using System.IO;

class Good
{
    void RethrowsAsAnotherException(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            throw new InvalidOperationException("cannot delete " + path, e);
        }
    }

    void BroadCatchThatRethrows(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e)
        {
            _logger.LogError(e, "cannot delete {Path}", path);
            throw new InvalidOperationException("cannot delete " + path, e);
        }
    }

    void BroadCatchThatRethrowsTheSameError(Action job)
    {
        try
        {
            job();
        }
        catch (Exception)
        {
            CleanUp();
            throw;
        }
    }

    void BareCatchThatRethrows(Action job)
    {
        try
        {
            job();
        }
        catch
        {
            CleanUp();
            throw;
        }
    }

    void BroadCatchThatRethrowsOnlyForOneCase(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e)
        {
            if (IsFatal(e))
            {
                throw;
            }
            failed = true;
        }
    }

    void BroadCatchWithAFilterThatNarrowsIt(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e) when (e is IOException)
        {
            failed = true;
        }
    }

    string NarrowCatchThatHandlesTheError(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (FileNotFoundException)
        {
            return "";
        }
    }

    void NarrowCatchThatLogsAndHandlesTheError(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            _logger.LogWarning(e, "cannot delete {Path}", path);
            failed = true;
        }
    }

    void NarrowCatchThatLogsAndRethrows(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            Console.Error.WriteLine(e);
            throw;
        }
    }

    int BroadCatchThatRethrowsInAThrowExpression(string path)
    {
        try
        {
            return File.ReadAllBytes(path).Length;
        }
        catch (Exception e)
        {
            return Fallback(path) ?? throw new InvalidOperationException("cannot read " + path, e);
        }
    }

    int BareCatchThatRethrowsInAThrowExpression(Func<int?> read)
    {
        try
        {
            return read() ?? 0;
        }
        catch
        {
            return read() ?? throw new InvalidOperationException("cannot read");
        }
    }

    void NarrowCatchThatCallsAReceiverThatOnlyEndsInLogger(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            auditLogger.Record(e);
        }
    }

    int ExceptionTypesWhoseNameOnlyStartsWithException(string path)
    {
        try
        {
            return File.ReadAllBytes(path).Length;
        }
        catch (ExceptionHandlingFailed)
        {
            return -1;
        }
    }

    int ExceptionTypeInAnotherNamespace(string path)
    {
        try
        {
            return File.ReadAllBytes(path).Length;
        }
        catch (Example.Exception)
        {
            return -1;
        }
        catch (IOException)
        {
            return -2;
        }
    }

    void LogsOutsideAHandler(string path)
    {
        _logger.LogInformation("deleting {Path}", path);
        Console.WriteLine("deleting " + path);
    }

    void EmptyBlocksThatAreNotHandlers(string path)
    {
        if (path == null)
        {
        }
        try
        {
            File.Delete(path);
        }
        finally
        {
        }
    }

    string BroadCatchThatReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e)
        {
            return "";
        }
    }

    string BroadCatchWithNoNameThatReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception)
        {
            return "";
        }
    }

    string BroadCatchWithTheFullNameThatReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (System.Exception e)
        {
            return "";
        }
    }

    string BroadCatchWithTheGlobalNameThatReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (global::System.Exception e)
        {
            return "";
        }
    }

    string BareCatchThatReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch
        {
            return "";
        }
    }

    void BareCatchThatSetsAnErrorState(Action job)
    {
        try
        {
            job();
        }
        catch
        {
            failed = true;
        }
    }

    void BroadCatchThatLogsAndRecordsTheFailure(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e)
        {
            _logger.LogError(e, "cannot delete");
            failed = true;
        }
    }

    void BroadCatchAfterANarrowOneThatRethrows(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            throw new InvalidOperationException("cannot delete", e);
        }
        catch (Exception e)
        {
            failed = true;
        }
    }
}
