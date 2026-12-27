// Code that D2 no-sql-string-concatenation must flag. Each flagged line ends with the expect
// marker, and a finding starts where the built text starts. This file is test data: it is not
// compiled.

package com.example.orders;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.Statement;
import java.text.MessageFormat;
import jakarta.persistence.EntityManager;
import org.neo4j.driver.Session;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.jdbc.core.simple.JdbcClient;

class OrderReport {
    private final JdbcTemplate jdbc;
    private final JdbcClient client;
    private final EntityManager em;

    // JDBC: each text call of the library.
    void jdbcCalls(Connection conn, Statement stmt, String id, String status) throws Exception {
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        stmt.executeUpdate("UPDATE orders SET status = '" + status + "' WHERE id = 1"); // proctor: expect
        stmt.executeLargeUpdate("DELETE FROM orders WHERE id = " + id); // proctor: expect
        stmt.execute("INSERT INTO audit (note) VALUES ('" + status + "')"); // proctor: expect
        stmt.addBatch("DELETE FROM orders WHERE status = '" + status + "'"); // proctor: expect
        conn.prepareStatement("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        conn.prepareCall("CALL archive(" + id + ")"); // proctor: expect
    }

    // Spring JDBC: each text call of the library.
    void springCalls(String id, String status) {
        jdbc.query("SELECT * FROM orders WHERE id = " + id, rowMapper); // proctor: expect
        jdbc.queryForObject("SELECT name FROM orders WHERE id = " + id, String.class); // proctor: expect
        jdbc.queryForList("SELECT * FROM orders WHERE status = '" + status + "'"); // proctor: expect
        jdbc.queryForMap("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        jdbc.queryForRowSet("SELECT * FROM orders WHERE id = " + id); // proctor: expect
        jdbc.queryForStream("SELECT * FROM orders WHERE id = " + id, rowMapper); // proctor: expect
        jdbc.update("UPDATE orders SET status = '" + status + "'"); // proctor: expect
        jdbc.batchUpdate("DELETE FROM orders WHERE id = " + id); // proctor: expect
        jdbc.execute("DELETE FROM orders WHERE id = " + id); // proctor: expect
        client.sql("SELECT * FROM orders WHERE id = " + id).query(Order.class).list(); // proctor: expect
    }

    // JPA and Hibernate: each text call of the library.
    void jpaCalls(String id, String status) {
        em.createQuery("SELECT o FROM Order o WHERE o.id = " + id); // proctor: expect
        em.createNativeQuery("SELECT * FROM orders WHERE status = '" + status + "'", Order.class); // proctor: expect
    }

    // The Neo4j driver: each text call of the library, with a Cypher keyword.
    void neo4jCalls(Session session, String name) {
        session.run("MATCH (p:Person {name: '" + name + "'}) RETURN p"); // proctor: expect
        session.executableQuery("MERGE (p:Person {name: '" + name + "'})"); // proctor: expect
        session.run("CREATE (p:Person {name: '" + name + "'})"); // proctor: expect
        session.run("UNWIND " + name + " AS n RETURN n"); // proctor: expect
        session.run("OPTIONAL MATCH (p:Person {name: '" + name + "'}) RETURN p"); // proctor: expect
    }

    // The other statement keywords of the list: `WITH`, `EXEC`, `EXECUTE` and `RETURN`, in any
    // letter case, and after white space and a bracket.
    void statementKeywords(Statement stmt, String id) throws Exception {
        stmt.executeQuery("WITH t AS (SELECT 1) SELECT * FROM t WHERE id = " + id); // proctor: expect
        stmt.execute("EXEC archive_order " + id); // proctor: expect
        stmt.execute("EXECUTE archive_order " + id); // proctor: expect
        stmt.execute("exec archive_order " + id); // proctor: expect
        stmt.executeQuery("  select * from orders where id = " + id); // proctor: expect
        stmt.executeQuery("(SELECT id FROM orders) UNION (SELECT id FROM old WHERE a = " + id + ")"); // proctor: expect
        stmt.executeQuery("SELECT*FROM orders WHERE id = " + id); // proctor: expect
        stmt.executeQuery("RETURN " + id); // proctor: expect
    }

    // The forms of built text: `+`, `String.format`, `MessageFormat.format`, and `.formatted`. A
    // text block cannot be here: its opening line ends with `"""`, so no marker can follow it. The
    // test of the binary holds the text block forms.
    void forms(Statement stmt, String id, String table) throws Exception {
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + id + " AND open = " + 1); // proctor: expect
        stmt.executeQuery(String.format("SELECT * FROM orders WHERE id = %s", id)); // proctor: expect
        stmt.executeQuery(String.format("SELECT * FROM %s WHERE id = %s", table, id)); // proctor: expect
        stmt.executeQuery(MessageFormat.format("SELECT * FROM orders WHERE id = {0}", id)); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE id = %s".formatted(id)); // proctor: expect
    }

    // A value that is not a name or a literal: a call, a field, brackets, a cast, a conditional.
    void kindsOfValue(Statement stmt, Order order) throws Exception {
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + order.getId()); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + order.id); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + (order.id + 1)); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + (long) order.id); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + (order.big ? "1" : "2")); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE id = " + ids[0]); // proctor: expect
    }

    // A table name beside a value: the value is still a finding. A name in lower case is not a
    // constant, and a name after `WHERE` is not a name position.
    void valueBesideAName(Statement stmt, String table, String id) throws Exception {
        stmt.executeQuery("SELECT * FROM " + table + " WHERE id = " + id); // proctor: expect
        stmt.executeQuery("SELECT * FROM orders WHERE " + table + " = 1"); // proctor: expect
        stmt.executeQuery("SELECT * FROM " + TABLE + " WHERE id = " + id); // proctor: expect
    }
}
