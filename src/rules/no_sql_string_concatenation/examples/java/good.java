// Code that D2 no-sql-string-concatenation must not flag: near misses. This file is test data: it
// is not compiled.

package com.example.orders;

import java.sql.Connection;
import java.sql.Statement;
import java.text.MessageFormat;
import java.util.concurrent.Executor;
import jakarta.persistence.EntityManager;
import org.neo4j.driver.Session;
import org.springframework.data.jpa.repository.Query;
import org.springframework.jdbc.core.JdbcTemplate;

interface OrderQueries {
    // Java allows only constants in an annotation, and an annotation is not a call.
    @Query("SELECT o FROM Order o WHERE " + Orders.OPEN_CONDITION)
    List<Order> open();
}

class OrderReport {
    private static final String TABLE = "orders";
    private static final int MAX_ROWS = 100;

    private final JdbcTemplate jdbc;
    private final EntityManager em;
    private final Logger logger;
    private final Executor executor;
    private final Cache cache;

    // A literal, and a literal with a parameter: the value goes in as a parameter.
    void parameters(Statement stmt, Connection conn, long id) throws Exception {
        stmt.executeQuery("SELECT * FROM orders WHERE id = 1");
        conn.prepareStatement("SELECT * FROM orders WHERE id = ?");
        jdbc.query("SELECT * FROM orders WHERE id = ?", rowMapper, id);
        em.createQuery("SELECT o FROM Order o WHERE o.id = :id").setParameter("id", id);
    }

    // A text block with no `.formatted` is a literal.
    void textBlock(Statement stmt) throws Exception {
        stmt.executeQuery("""
            SELECT * FROM orders
            WHERE open = true
            """);
    }

    // Each part is a constant: a literal, or a name in capitals alone or after a qualifier.
    void constants(Statement stmt) throws Exception {
        stmt.executeQuery("SELECT * FROM " + TABLE + " LIMIT " + MAX_ROWS);
        stmt.executeQuery("SELECT * FROM " + Orders.TABLE);
        stmt.executeQuery("SELECT * FROM orders WHERE open = " + true);
        stmt.executeQuery("SELECT * FROM orders LIMIT " + 10);
        stmt.executeQuery("SELECT * FROM orders " + "WHERE open = 1");
        stmt.executeQuery(String.format("SELECT * FROM orders LIMIT %d", MAX_ROWS));
        stmt.executeQuery("SELECT * FROM orders LIMIT %d".formatted(10));
        stmt.executeQuery(MessageFormat.format("SELECT * FROM orders LIMIT {0}", MAX_ROWS));
    }

    // A value straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` stands where SQL wants a
    // name, and a parameter cannot go there.
    void names(Statement stmt, String table, String other) throws Exception {
        stmt.executeQuery("SELECT count(*) FROM " + table);
        stmt.executeQuery("SELECT * FROM orders o JOIN " + other + " ON o.id = 1");
        stmt.executeQuery("select * from " + table + " where open = 1");
        stmt.executeUpdate("INSERT INTO " + table + " (id) VALUES (1)");
        stmt.executeUpdate("UPDATE " + table + " SET open = 0");
        stmt.execute("CREATE TABLE " + table + " (id int)");
        stmt.executeQuery("SELECT * FROM " + table + " JOIN " + other + " ON 1 = 1");
        stmt.executeQuery(String.format("SELECT * FROM %s", table));
        stmt.executeQuery(String.format("SELECT * FROM %s JOIN %s ON 1 = 1", table, other));
        stmt.executeQuery("SELECT * FROM %s".formatted(table));
        stmt.executeQuery(MessageFormat.format("SELECT * FROM {0}", table));
        stmt.executeQuery("""
            SELECT * FROM %s
            """.formatted(table));
    }

    // The text does not start with a statement keyword, or the call is not on the list.
    void notAQuery(String name, String key, Runnable task) throws Exception {
        logger.info("Select " + name);
        executor.execute(task);
        cache.update("Updated " + key);
        jdbc.query("Selected " + name, rowMapper);
        jdbc.update("Updated rows of " + name);
        jdbc.execute("create-react-app " + name);
        jdbc.query("Order " + name + " found", rowMapper);
        jdbc.queryForList("");
        stmt.setString("SELECT * FROM orders WHERE id = " + name);
        stmt.executeQuery("SELECT * FROM orders", "SELECT " + name);
    }

    // Text built in a variable first is missed, by design: the call sees a name.
    void builtInAVariable(Statement stmt, String id, String status) throws Exception {
        String sql = "SELECT * FROM orders WHERE id = " + id;
        stmt.executeQuery(sql);
        sql += " AND status = '" + status + "'";
        StringBuilder text = new StringBuilder("SELECT * FROM orders WHERE id = ");
        text.append(id);
        stmt.executeQuery(text.toString());
    }

    // A text whose first part is not a literal is missed, by design.
    void firstPartIsNotALiteral(Statement stmt, String columns) throws Exception {
        stmt.executeQuery(columns + " FROM orders");
    }

    // Cypher, with a parameter.
    void cypher(Session session, String name) {
        session.run("MATCH (p:Person {name: $name}) RETURN p", Map.of("name", name));
    }
}
