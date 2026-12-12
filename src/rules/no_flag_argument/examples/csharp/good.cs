// Code that F2 no-flag-argument must leave alone. No line ends with the expect marker. This file
// is test data: it is not compiled.

public class Good : Base, IThing
{
    private void APrivateMethod(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    protected void AProtectedMethod(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    internal void AnInternalMethod(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    void ADefaultAccessMethod(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public override void AnOverride(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public Good(bool flag)
    {
        if (flag)
        {
            mode = 1;
        }
        else
        {
            mode = 2;
        }
    }

    // An explicit interface implementation has no `public` keyword, and the interface fixes its
    // signature.
    void IThing.AnExplicitImplementation(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void ABodyWithNoElse(bool flag)
    {
        if (flag)
        {
            On();
        }
    }

    public void AnIfWithAnElseThatIsFollowedByMore(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
        Finish();
    }

    public void ABodyThatStartsWithAGuardAndGoesOn(bool dryRun)
    {
        if (dryRun)
        {
            return;
        }
        Write();
    }

    public void AnIfWithAnElseAfterOtherWork(bool flag)
    {
        Prepare();
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void TheBooleanIsUsedLater(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
        Record(flag);
    }

    public void TheBooleanIsPassedOn(bool flag)
    {
        Log(flag);
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void TheConditionIsAField(bool flag)
    {
        if (this.flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void TheConditionIsACall(bool flag)
    {
        if (Ready())
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void TheConditionHasMoreThanTheFlag(bool flag, bool other)
    {
        if (flag && other)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void TheParameterIsNotABoolean(int count)
    {
        if (count > 3)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    // The condition is the parameter, but the parameter is not a boolean.
    public void TheConditionIsAParameterThatIsNotABoolean(int count)
    {
        if (count)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public int ATernaryInAnExpressionBody(bool flag) => flag ? 1 : 2;
}

public interface IThing
{
    // A member declared in an interface: the interface fixes the signature.
    void AnInterfaceMember(bool flag);

    void ADefaultInterfaceMember(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }

    public void APublicDefaultInterfaceMember(bool flag)
    {
        if (flag)
        {
            On();
        }
        else
        {
            Off();
        }
    }
}
