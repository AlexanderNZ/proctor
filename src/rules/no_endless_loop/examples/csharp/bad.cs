// Code that R7a no-endless-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

class Bad
{
    void WhileTrue()
    {
        while (true) // proctor: expect
        {
            Poll();
        }
    }

    void ForWithNothing()
    {
        for (;;) // proctor: expect
        {
            Poll();
        }
    }

    void DoWhileTrue()
    {
        do // proctor: expect
        {
            Poll();
        } while (true);
    }

    void ABreakIsNotALimit(Ready ready)
    {
        while (true) // proctor: expect
        {
            if (ready.IsSet())
            {
                break;
            }
        }
    }

    void ABreakInAForIsNotALimit(Ready ready)
    {
        for (;;) // proctor: expect
        {
            if (ready.IsSet())
            {
                break;
            }
        }
    }

    void ABreakInADoIsNotALimit(Ready ready)
    {
        do // proctor: expect
        {
            if (ready.IsSet())
            {
                break;
            }
        } while (true);
    }

    void ExtraSpaces()
    {
        while ( true ) // proctor: expect
        {
            Poll();
        }
    }

    void ALoopWithoutBraces()
    {
        while (true) Poll(); // proctor: expect
    }

    async Task AnAsyncLoop()
    {
        while (true) // proctor: expect
        {
            await PollAsync();
        }
    }

    void ALoopInALambda()
    {
        Action worker = () =>
        {
            while (true) // proctor: expect
            {
                Poll();
            }
        };
        worker();
    }

    void NestedLoops()
    {
        while (true) // proctor: expect
        {
            for (;;) // proctor: expect
            {
                return;
            }
        }
    }
}
