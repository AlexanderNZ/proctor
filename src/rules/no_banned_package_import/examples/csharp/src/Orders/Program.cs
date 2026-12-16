// A file in no layer: no list applies to it. It also keeps each entry of the lists alive, as
// the design asks: an entry must match an import somewhere in the repository.
using Microsoft.AspNetCore.Builder;
using Microsoft.AspNetCore.Mvc;
using Microsoft.EntityFrameworkCore;
using System.Web;

namespace Orders;

public class Program {}
