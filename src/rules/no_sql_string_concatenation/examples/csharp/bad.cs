// Code that D2 no-sql-string-concatenation must flag. Each flagged line ends with the expect
// marker, and a finding starts where the built text starts. This file is test data: it is not
// compiled.

using Dapper;
using Microsoft.Data.SqlClient;
using Microsoft.EntityFrameworkCore;
using Neo4j.Driver;
using System.Data;
using System.Threading.Tasks;

namespace Example.Orders;

public class OrderReport
{
    // ADO.NET: the first argument of a constructor of a type whose name ends in `Command`, and the
    // value of `CommandText`.
    public void AdoNetCalls(SqlConnection conn, string id, string status)
    {
        var select = new SqlCommand("SELECT * FROM orders WHERE id = " + id, conn); // proctor: expect
        var update = new SqlCommand("UPDATE orders SET status = '" + status + "'", conn); // proctor: expect
        var npgsql = new NpgsqlCommand("DELETE FROM orders WHERE id = " + id); // proctor: expect
        var qualified = new Data.SqlClient.SqlCommand("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        select.CommandText = "SELECT * FROM orders WHERE id = " + id; // proctor: expect
        update.CommandText = $"UPDATE orders SET status = '{status}'"; // proctor: expect
    }

    // Dapper: each text call of the library, with and without `Async` and a type argument.
    public async Task DapperCalls(IDbConnection conn, string id)
    {
        conn.Query("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.Query<Order>("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        await conn.QueryAsync<Order>("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.QueryFirst<Order>("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.QueryFirstOrDefault<Order>("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.QuerySingle<Order>("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.QuerySingleOrDefault<Order>("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.QueryMultiple("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.Execute("DELETE FROM orders WHERE id = " + id); // proctor: expect
        await conn.ExecuteAsync("DELETE FROM orders WHERE id = " + id); // proctor: expect
        conn.ExecuteScalar<int>("SELECT count(*) FROM orders WHERE id = " + id); // proctor: expect
        conn.ExecuteReader("SELECT * FROM orders WHERE id = " + id); // proctor: expect
    }

    // EF Core: each raw call of the library.
    public async Task EfCoreCalls(AppDbContext db, string id)
    {
        db.Orders.FromSqlRaw("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        db.Database.ExecuteSqlRaw("DELETE FROM orders WHERE id = " + id); // proctor: expect
        await db.Database.ExecuteSqlRawAsync("DELETE FROM orders WHERE id = " + id); // proctor: expect
        db.Database.SqlQueryRaw<int>("SELECT id FROM orders WHERE id = " + id); // proctor: expect
    }

    // The Neo4j driver: each text call of the library, with a Cypher keyword.
    public async Task Neo4jCalls(IAsyncSession session, IDriver driver, string name)
    {
        await session.RunAsync("MATCH (p:Person {name: '" + name + "'}) RETURN p"); // proctor: expect
        session.Run("MERGE (p:Person {name: '" + name + "'})"); // proctor: expect
        driver.ExecutableQuery("CREATE (p:Person {name: '" + name + "'})"); // proctor: expect
        await session.RunAsync("UNWIND " + name + " AS n RETURN n"); // proctor: expect
        await session.RunAsync("OPTIONAL MATCH (p:Person {name: '" + name + "'}) RETURN p"); // proctor: expect
    }

    // The other statement keywords of the list, in any letter case, and after white space and a
    // bracket.
    public void StatementKeywords(IDbConnection conn, string id)
    {
        conn.Query("WITH t AS (SELECT 1) SELECT * FROM t WHERE id = " + id); // proctor: expect
        conn.Execute("EXEC archive_order " + id); // proctor: expect
        conn.Execute("EXECUTE archive_order " + id); // proctor: expect
        conn.Execute("exec archive_order " + id); // proctor: expect
        conn.Query("  select * from orders where id = " + id); // proctor: expect
        conn.Query("(SELECT id FROM orders) UNION (SELECT id FROM old WHERE a = " + id + ")"); // proctor: expect
        conn.Query("SELECT*FROM orders WHERE id = " + id); // proctor: expect
        conn.Execute("CALL archive(" + id + ")"); // proctor: expect
    }

    // The forms of built text: `+`, an interpolated string in each of its spellings, and
    // `string.Format`.
    public void Forms(IDbConnection conn, string id, string table)
    {
        conn.Query("SELECT * FROM orders WHERE id = " + id + " AND open = " + 1); // proctor: expect
        conn.Query(@"SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.Query($"SELECT * FROM orders WHERE id = {id}"); // proctor: expect
        conn.Query($@"SELECT * FROM orders WHERE id = {id}"); // proctor: expect
        conn.Query(@$"SELECT * FROM orders WHERE id = {id}"); // proctor: expect
        conn.Query($"""SELECT * FROM orders WHERE id = {id}"""); // proctor: expect
        conn.Query($"SELECT * FROM {table} WHERE id = {id}"); // proctor: expect
        conn.Query($"SELECT * FROM orders WHERE id = {id,5:N2}"); // proctor: expect
        conn.Query($"SELECT * FROM orders WHERE open = {1}" + " AND id = " + id); // proctor: expect
        conn.Query($"SELECT * FROM orders WHERE id = {id}" + " AND open = 1"); // proctor: expect
        conn.Query(string.Format("SELECT * FROM orders WHERE id = {0}", id)); // proctor: expect
        conn.Query(String.Format("SELECT * FROM orders WHERE id = {0}", id)); // proctor: expect
        conn.Query(String.Format("SELECT * FROM {0} WHERE id = {1}", table, id)); // proctor: expect
    }

    // A value that is not a name or a literal: a call, a member, brackets, a conversion.
    public void KindsOfValue(IDbConnection conn, Order order)
    {
        conn.Query("SELECT * FROM orders WHERE id = " + order.GetId()); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE id = " + order.Id); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE id = " + (order.Id + 1)); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE id = " + (long)order.Id); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE id = " + (order.Big ? "1" : "2")); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE id = " + ids[0]); // proctor: expect
        conn.Query($"SELECT * FROM orders WHERE id = {order.Id}"); // proctor: expect
    }

    // A table name beside a value: the value is still a finding. A name in lower case is not a
    // constant, a name after `WHERE` is not a name position, and a name in PascalCase is a value.
    public void ValueBesideAName(IDbConnection conn, string table, string id)
    {
        conn.Query("SELECT * FROM " + table + " WHERE id = " + id); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE " + table + " = 1"); // proctor: expect
        conn.Query("SELECT * FROM orders WHERE status = " + Status.Active); // proctor: expect
        conn.Query($"SELECT * FROM {table} WHERE id = {id}"); // proctor: expect
    }
}
