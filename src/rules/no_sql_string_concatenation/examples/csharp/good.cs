// Code that D2 no-sql-string-concatenation must not flag: near misses. This file is test data: it
// is not compiled.

using Dapper;
using Microsoft.Data.SqlClient;
using Microsoft.EntityFrameworkCore;
using Neo4j.Driver;
using System.Data;
using System.Threading.Tasks;

namespace Example.Orders;

public class OrderReport
{
    private const string TABLE = "orders";
    private const int MAX_ROWS = 100;

    private readonly ILogger logger;
    private readonly Cache cache;

    // A literal, a literal with a parameter, and a verbatim or a raw literal.
    public void Parameters(IDbConnection conn, SqlConnection sql, int id)
    {
        conn.Query("SELECT * FROM orders WHERE id = 1");
        conn.Query("SELECT * FROM orders WHERE id = @id", new { id });
        conn.Query(@"SELECT * FROM orders WHERE id = @id", new { id });
        conn.Query("""SELECT * FROM orders WHERE id = @id""", new { id });
        var cmd = new SqlCommand("SELECT * FROM orders WHERE id = @id", sql);
        cmd.CommandText = "SELECT * FROM orders WHERE id = @id";
    }

    // Each part is a constant: a literal, or a name in capitals alone or after a qualifier.
    public void Constants(IDbConnection conn)
    {
        conn.Query("SELECT * FROM " + TABLE + " LIMIT " + MAX_ROWS);
        conn.Query("SELECT * FROM " + Orders.TABLE);
        conn.Query("SELECT * FROM orders WHERE open = " + true);
        conn.Query("SELECT * FROM orders LIMIT " + 10);
        conn.Query("SELECT * FROM orders " + "WHERE open = 1");
        conn.Query($"SELECT * FROM orders LIMIT {MAX_ROWS}");
        conn.Query($"SELECT * FROM orders LIMIT {10}");
        conn.Query(string.Format("SELECT * FROM orders LIMIT {0}", MAX_ROWS));
    }

    // A value straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` stands where SQL wants a
    // name, and a parameter cannot go there.
    public void Names(IDbConnection conn, string table, string other)
    {
        conn.Query("SELECT count(*) FROM " + table);
        conn.Query("SELECT * FROM orders o JOIN " + other + " ON o.id = 1");
        conn.Query("select * from " + table + " where open = 1");
        conn.Execute("INSERT INTO " + table + " (id) VALUES (1)");
        conn.Execute("UPDATE " + table + " SET open = 0");
        conn.Execute("CREATE TABLE " + table + " (id int)");
        conn.Query($"SELECT * FROM {table}");
        conn.Query($"SELECT * FROM {table} JOIN {other} ON 1 = 1");
        conn.Query($@"SELECT * FROM {table}");
        conn.Query($"""SELECT * FROM {table}""");
        conn.Query(string.Format("SELECT * FROM {0}", table));
        conn.Query(String.Format("SELECT * FROM {0} JOIN {1} ON 1 = 1", table, other));
    }

    // `FromSql`, `FromSqlInterpolated`, `ExecuteSql`, `ExecuteSqlInterpolated` and `SqlQuery` take
    // a `FormattableString` and send each `{..}` as a parameter.
    public async Task Formattable(AppDbContext db, int id)
    {
        db.Orders.FromSql($"SELECT * FROM orders WHERE id = {id}");
        db.Orders.FromSqlInterpolated($"SELECT * FROM orders WHERE id = {id}");
        db.Database.ExecuteSql($"DELETE FROM orders WHERE id = {id}");
        await db.Database.ExecuteSqlInterpolatedAsync($"DELETE FROM orders WHERE id = {id}");
        db.Database.SqlQuery<int>($"SELECT id FROM orders WHERE id = {id}");
    }

    // The text does not start with a statement keyword, or the call is not on the list.
    public void NotAQuery(IDbConnection conn, string name, string key, Action task)
    {
        logger.Info("Select " + name);
        Task.Run(task);
        Task.Run(() => conn.Query("Selected " + name));
        cache.Update("Updated " + key);
        conn.Query("Selected " + name);
        conn.Execute("Updated rows of " + name);
        conn.Execute("create-react-app " + name);
        conn.Query($"Order {name} found");
        conn.Query("SELECT * FROM orders", new { name = "SELECT " + name });
        conn.Query("SELECT * FROM orders", "SELECT " + name);
        conn.Open("SELECT * FROM orders WHERE id = " + name);
    }

    // Text built in a variable first is missed, by design: the call sees a name.
    public void BuiltInAVariable(IDbConnection conn, string id, string status)
    {
        var sql = "SELECT * FROM orders WHERE id = " + id;
        conn.Query(sql);
        sql += " AND status = '" + status + "'";
        var text = new StringBuilder("SELECT * FROM orders WHERE id = ");
        text.Append(id);
        conn.Query(text.ToString());
    }

    // A text whose first part is not a literal is missed, by design.
    public void FirstPartIsNotALiteral(IDbConnection conn, string columns)
    {
        conn.Query(columns + " FROM orders");
        conn.Query($"{columns} FROM orders");
    }

    // Cypher, with a parameter.
    public async Task Cypher(IAsyncSession session, string name)
    {
        await session.RunAsync("MATCH (p:Person {name: $name}) RETURN p", new { name });
    }
}
