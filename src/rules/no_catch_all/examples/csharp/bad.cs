// Code that C1 no-catch-all must catch. Each line that it must flag ends with
// the expect marker. This file is test data: it is not compiled.

using System;
using System.IO;

class Bad
{
    string CatchesNamedException(string path)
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

    string CatchesUnnamedException(string path)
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

    string CatchesExceptionWithItsNamespace(string path)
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

    string CatchesExceptionWithTheGlobalAlias(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (global::System.Exception) // proctor: expect
        {
            return "";
        }
    }

    string BareCatch(string path)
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

    string CatchAllThatLogsAndReturnsAFallback(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e) // proctor: expect
        {
            _logger.LogWarning(e, "cannot read {Path}", path);
            return "";
        }
    }

    string CatchAllThatDoesNothing(string path)
    {
        try { return File.ReadAllText(path); }
        catch (Exception) { } // proctor: expect
        return "";
    }

    string CatchAllInsideACatchThatRethrows(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (IOException e)
        {
            try
            {
                CleanUp(path);
            }
            catch (Exception inner) // proctor: expect
            {
                _logger.LogWarning(inner, "cleanup failed");
            }
            throw new InvalidOperationException("cannot read " + path, e);
        }
    }

    string CatchAllAfterANarrowCatch(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (IOException e)
        {
            _logger.LogWarning(e, "cannot read {Path}", path);
            return "";
        }
        catch (Exception e) // proctor: expect
        {
            _logger.LogError(e, "unexpected");
            return "";
        }
    }
}
