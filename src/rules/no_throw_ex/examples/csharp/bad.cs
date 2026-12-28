// Code that C9 no-throw-ex must flag. Each flagged line ends with the expect marker. The
// finding starts at `throw`, so the marker is on the line of `throw`.
// This file is test data: it is not compiled.

using System;
using System.IO;
using System.Threading.Tasks;

public class Bad
{
    private readonly ILog log;

    public void RethrowAfterLogging(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            log.Warn(e.Message);
            throw e; // proctor: expect
        }
    }

    public void RethrowOnly(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (Exception ex)
        {
            throw ex; // proctor: expect
        }
    }

    public void RethrowFromAFilteredCatch(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e) when (path.Length > 0)
        {
            throw e; // proctor: expect
        }
    }

    public void RethrowInABranch(string path, bool strict)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            if (strict)
            {
                throw e; // proctor: expect
            }
            log.Warn(e.Message);
        }
    }

    public void RethrowInASwitch(string path, int mode)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            switch (mode)
            {
                case 1:
                    throw e; // proctor: expect
                default:
                    break;
            }
        }
    }

    public void RethrowInATryInsideTheCatch(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException e)
        {
            try
            {
                log.Warn(e.Message);
                throw e; // proctor: expect
            }
            finally
            {
                log.Flush();
            }
        }
    }

    public void InnerCatchThrowsTheOuterVariable(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException outer)
        {
            try
            {
                File.Delete(path + ".bak");
            }
            catch (UnauthorizedAccessException inner)
            {
                throw outer; // proctor: expect
            }
        }
    }

    public void InnerCatchThrowsItsOwnVariable(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException outer)
        {
            try
            {
                File.Delete(path + ".bak");
            }
            catch (UnauthorizedAccessException inner)
            {
                throw inner; // proctor: expect
            }
        }
    }

    public void TwoCatchesOfOneTry(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException first)
        {
            throw first; // proctor: expect
        }
        catch (UnauthorizedAccessException second)
        {
            throw second; // proctor: expect
        }
    }

    public async Task RethrowInAnAsyncMethod(string path)
    {
        try
        {
            await DeleteAsync(path);
        }
        catch (IOException e)
        {
            throw e; // proctor: expect
        }
    }

    public void ACatchInsideALambda(string path)
    {
        Action run = () =>
        {
            try
            {
                File.Delete(path);
            }
            catch (IOException e)
            {
                throw e; // proctor: expect
            }
        };
        run();
    }

    public void ACatchInsideALocalFunction(string path)
    {
        void Run()
        {
            try
            {
                File.Delete(path);
            }
            catch (IOException e)
            {
                throw e; // proctor: expect
            }
        }
        Run();
    }

    public void ACatchInsideAnAnonymousMethod(string path)
    {
        Action run = delegate
        {
            try
            {
                File.Delete(path);
            }
            catch (IOException e)
            {
                throw e; // proctor: expect
            }
        };
        run();
    }
}
