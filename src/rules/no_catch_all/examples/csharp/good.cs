// Code that C1 no-catch-all must leave alone. This file is test data: it is
// not compiled.

using System;
using System.IO;

class Good
{
    string CatchesANarrowerType(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (IOException e)
        {
            return "";
        }
    }

    string CatchesANarrowerTypeWithItsNamespace(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (System.IO.IOException)
        {
            return "";
        }
    }

    string CatchesATypeWhoseNameEndsInException(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (ArgumentException)
        {
            return "";
        }
    }

    string CatchesExceptionWithAFilter(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException)
        {
            return "";
        }
    }

    string CatchesUnnamedExceptionWithAFilter(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception) when (IsExpected(path))
        {
            return "";
        }
    }

    string BareCatchWithAFilter(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch when (IsExpected(path))
        {
            return "";
        }
    }

    string CatchAllThatRethrowsTheSameError(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e)
        {
            _logger.LogError(e, "cannot read {Path}", path);
            throw;
        }
    }

    string CatchAllThatWrapsTheError(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e)
        {
            throw new InvalidOperationException("cannot read " + path, e);
        }
    }

    string CatchAllThatThrowsTheNamedError(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e)
        {
            throw e;
        }
    }

    string CatchAllWithTheNamespaceThatRethrows(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (System.Exception)
        {
            CleanUp(path);
            throw;
        }
    }

    string CatchAllWithTheGlobalAliasThatRethrows(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (global::System.Exception e)
        {
            throw new InvalidOperationException("cannot read " + path, e);
        }
    }

    string BareCatchThatRethrows(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch
        {
            CleanUp(path);
            throw;
        }
    }

    string CatchAllThatRethrowsInABranch(string path, bool strict)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e)
        {
            if (strict)
            {
                throw;
            }
            return "";
        }
    }

    string CatchAllWithAThrowExpression(string path)
    {
        try
        {
            return File.ReadAllText(path);
        }
        catch (Exception e)
        {
            return Fallback(path) ?? throw new InvalidOperationException("no fallback", e);
        }
    }

    // A comment that holds the words catch (Exception e) { return ""; } is not code.
    string TheWordsInAString()
    {
        return "try { Run(); } catch (Exception e) { return null; }";
    }
}
