// Code that R1 no-swallowed-error must catch. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.

using System;
using System.Diagnostics;
using System.IO;
using System.Threading.Tasks;

class Bad
{
    void EmptyCatch(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) { } // proctor: expect
    }

    void EmptyCatchOverTwoLines(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
        }
    }

    void EmptyCatchWithNoName(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException) { } // proctor: expect
    }

    void CatchWithOnlyAComment(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            // The file is optional.
        }
    }

    void CatchWithOnlyATodo(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            // TODO handle this
        }
    }

    void CatchWithOnlyAFixmeBlockComment(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            /* FIXME: the caller should hear about this */
        }
    }

    void CatchThatOnlyWritesToTheConsole(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            Console.WriteLine("cannot delete " + path);
        }
    }

    void CatchThatOnlyWritesToStderr(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            Console.Error.WriteLine($"cannot delete {path}: {e}");
        }
    }

    void CatchThatOnlyWritesToTheDebugOutput(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            Debug.WriteLine(e);
        }
    }

    void CatchThatOnlyLogs(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            _logger.LogWarning(e, "cannot delete {Path}", path);
        }
    }

    void CatchThatOnlyLogsTwiceWithAComment(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) // proctor: expect
        {
            // Retrying is someone else's job.
            Log.Error(e, "cannot delete {Path}", path);
            this.logger.Debug("the file stays");
        }
    }

    async Task CatchThatOnlyLogsWithAnAwait(string path)
    {
        try
        {
            await DeleteAsync(path);
        }
        catch (IOException e) // proctor: expect
        {
            await logger.ErrorAsync(e);
        }
    }

    void EmptyCatchWithAFilter(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) when (e.HResult == 32) { } // proctor: expect
    }

    string BroadCatchThatReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e) // proctor: expect
        {
            return "";
        }
    }

    string BroadCatchWithNoName(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception) // proctor: expect
        {
            return "";
        }
    }

    string BroadCatchWithTheFullName(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (System.Exception e) // proctor: expect
        {
            return "";
        }
    }

    string BroadCatchWithTheGlobalName(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (global::System.Exception e) // proctor: expect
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
        catch // proctor: expect
        {
            return "";
        }
    }

    void BareCatchThatSetsAFlag(Action job)
    {
        try
        {
            job();
        }
        catch // proctor: expect
        {
            failed = true;
        }
    }

    void BroadCatchThatLogsAndCarriesOn(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception e) // proctor: expect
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
        catch (Exception e) // proctor: expect
        {
            failed = true;
        }
    }

    void SwallowedCatchInsideAHandlerThatRethrows(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            try
            {
                File.Delete(Backup(path));
            }
            catch (IOException) { } // proctor: expect
            throw new InvalidOperationException("cannot delete", e);
        }
    }
}
