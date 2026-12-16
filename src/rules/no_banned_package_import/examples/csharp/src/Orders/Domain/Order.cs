global using Microsoft.EntityFrameworkCore.Infrastructure; // proctor: expect
using System;
using System.Collections.Generic;
using Microsoft.EntityFrameworkCoreX;
using Microsoft.EntityFrameworkCore; // proctor: expect
using static Microsoft.EntityFrameworkCore.EF; // proctor: expect
using Db = Microsoft.EntityFrameworkCore.DbContext; // proctor: expect
using Microsoft.AspNetCore.Http; // proctor: expect
using Microsoft.AspNetCore.Mvc; // proctor: expect

// using Microsoft.EntityFrameworkCore.Design;

namespace Orders.Domain;

// A name written in full with no using is not read, by design.
public class Order : Microsoft.EntityFrameworkCore.DbContext
{
    private const string Note = "using Microsoft.EntityFrameworkCore.Design;";

    public void Save()
    {
        // A using statement of code is no import.
        using (var scope = new Scope())
        {
        }
    }
}
