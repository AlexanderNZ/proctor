// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled.

package com.example.orders;

import static org.mockito.BDDMockito.given;
import static org.mockito.Mockito.when;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import jakarta.persistence.EntityManager;
import org.springframework.data.domain.PageRequest;
import org.springframework.jdbc.core.JdbcTemplate;

class OrderService {
    private final OrderRepository orders;
    private final Repository repository;
    private final OrderRepositoryFactory factories;

    // A read in the iterable of an enhanced `for` runs once.
    void readInTheIterable() {
        for (Order order : orders.findAll()) {
            handle(order);
        }
    }

    // A read in a `while` condition is a cursor or a retry, and the header is out.
    void readInTheWhileCondition(String token) {
        while (orders.existsByToken(token)) {
            token = next(token);
        }
    }

    // A read in the condition or the update of a `for` is in the header too.
    void readInTheForHeader() {
        for (long n = orders.countAll(); n > 0; n = orders.countAll()) {
            shrink();
        }
    }

    // Writes in a loop are not reads.
    void writesInALoop(List<Order> batch) {
        for (Order order : batch) {
            orders.save(order);
            orders.delete(order);
            orders.updateStatus(order);
        }
    }

    // A page at a time is the right way to walk a large table.
    void pageLoop() {
        int page = 0;
        while (page < 10) {
            orders.findAll(PageRequest.of(page, 100));
            page++;
        }
    }

    // A Mockito stub reads nothing.
    void stubsInALoop(List<Long> ids) {
        for (Long id : ids) {
            when(orders.findById(id)).thenReturn(Optional.empty());
            given(orders.findById(id)).willReturn(Optional.empty());
        }
    }

    // `Optional.map(..)` has no stream start, so it does not iterate.
    Optional<Order> optionalMap(Optional<Long> id) {
        id.map(orders::findById);
        return id.map(value -> orders.findById(value)).orElse(null);
    }

    // A field of the bare type `Repository` is a git or a code-hosting repository.
    void bareRepositoryType(List<String> refs) {
        for (String ref : refs) {
            repository.findRef(ref);
        }
    }

    // A type that only starts like a repository's name is not one.
    void typeThatDoesNotEndWithTheWord(List<String> names) {
        for (String name : names) {
            factories.findByName(name);
        }
    }

    // A local and a parameter with a repository's type are a test's fake or a value.
    void localAndParameter(List<Long> ids, InvoiceRepository invoices) {
        OrderRepository local = make();
        for (Long id : ids) {
            local.findById(id);
            invoices.findById(id);
        }
    }

    // `getReferenceById` returns a proxy with no query.
    void references(List<Long> ids) {
        for (Long id : ids) {
            orders.getReferenceById(id);
        }
    }

    // A method on the field that does not read.
    void notAReadMethod(List<Long> ids) {
        for (Long id : ids) {
            orders.flush();
            orders.toString();
        }
    }

    // A read before the loop, and its result used inside it.
    void readBeforeTheLoop(List<Long> ids) {
        Map<Long, Order> found = orders.findAllById(ids);
        for (Long id : ids) {
            handle(found.get(id));
        }
    }

    // A method reference passed to a method that is not one that iterates.
    void methodReferenceToAnotherMethod(List<Long> ids, Map<Long, Order> cache) {
        for (Long id : ids) {
            cache.computeIfAbsent(id, orders::findById);
        }
    }

    // A lambda passed to `map` on a value that is not a stream.
    void mapWithNoStreamStart(Result result) {
        result.map(value -> orders.findById(value));
    }

    // A read outside any loop.
    Optional<Order> one(Long id) {
        return orders.findById(id);
    }
}

// Mark 2: the read calls of the database libraries. This file imports JDBC, Spring JDBC and JPA,
// and does not import the Neo4j driver.
class LibraryReads {
    private final JdbcTemplate jdbc;
    private final EntityManager em;

    // A read in the header of a loop runs once, or is a cursor.
    void readInTheHeader(Statement stmt) throws Exception {
        for (Row row : jdbc.queryForList("SELECT * FROM orders")) {
            handle(row);
        }
        while (stmt.executeQuery("SELECT 1").next()) {
            shrink();
        }
    }

    // A prepare call in a loop is not a read: the call that runs it is outside the loop.
    void prepareInTheLoop(List<Long> ids, Connection conn) throws Exception {
        PreparedStatement ps = null;
        for (long id : ids) {
            ps = conn.prepareStatement("SELECT * FROM orders WHERE id = ?");
        }
        ResultSet rs = ps.executeQuery();
    }

    // Writes in a loop are not reads, whatever the name of the call.
    void writesInALoop(List<Long> ids, Statement stmt) throws Exception {
        for (Long id : ids) {
            stmt.executeUpdate("UPDATE orders SET seen = 1");
            stmt.executeQuery("UPDATE orders SET seen = 1");
            stmt.execute("INSERT INTO orders VALUES (1)");
            stmt.execute();
            jdbc.update("DELETE FROM orders");
            jdbc.queryForList("WITH t AS (SELECT 1) DELETE FROM orders");
            jdbc.queryForObject("UPDATE orders SET seen = 1 RETURNING id", Long.class);
            em.createQuery("DELETE FROM Order o").getSingleResult();
            em.persist(order);
        }
    }

    // A page at a time is the right way to walk a large table.
    void pageForms(int size) {
        int page = 0;
        while (page < 10) {
            jdbc.queryForList("SELECT * FROM orders LIMIT ? OFFSET ?", size, page * size);
            jdbc.queryForList("SELECT * FROM orders LIMIT :size");
            jdbc.queryForList("SELECT * FROM orders LIMIT $2");
            jdbc.queryForList("SELECT * FROM orders ORDER BY id OFFSET ? ROWS FETCH NEXT ? ROWS ONLY", page * size, size);
            em.createQuery("SELECT o FROM Order o").setFirstResult(page * size).setMaxResults(size).getResultList();
            em.createQuery("SELECT o FROM Order o")
                .setMaxResults(size)
                .setFirstResult(page * size)
                .getResultList();
            page++;
        }
    }

    // A Mockito stub reads nothing.
    void stubsInALoop(List<Long> ids) {
        for (Long id : ids) {
            when(jdbc.queryForObject("SELECT * FROM orders", Order.class)).thenReturn(order);
            given(em.createQuery("SELECT o FROM Order o").getResultList()).willReturn(List.of());
        }
    }

    // `Optional.map(..)` has no stream start, so it does not iterate.
    Order optionalMap(Optional<Long> id) {
        return id.map(value -> jdbc.queryForObject("SELECT * FROM orders", Order.class)).orElse(null);
    }

    // The Neo4j driver is not imported in this file, so `run` is any other method called `run`.
    void noImportNoRead(List<Long> ids, Session session) {
        for (Long id : ids) {
            session.run("MATCH (o:Order) RETURN o");
            driver.executableQuery("MATCH (o:Order) RETURN o").execute();
        }
    }

    // `execute` with no text, or with a text that is not a read, is not a read.
    void executeWithNoReadText(List<Long> ids, Statement stmt) throws Exception {
        for (Long id : ids) {
            stmt.execute(sqlOf(id));
            stmt.execute("CALL refresh_orders()");
        }
    }

    // `find` that names no type is not the read of an entity.
    void findWithoutAType(List<Long> ids) {
        for (Long id : ids) {
            em.find(id);
            em.persist(id);
            em.flush();
        }
    }

    // A read before the loop, and its result used inside it.
    void readBeforeTheLoop(List<Long> ids) {
        List<Order> found = jdbc.queryForList("SELECT * FROM orders WHERE id IN (?)", ids);
        for (Long id : ids) {
            handle(found.get(id));
        }
    }

    // A read outside any loop.
    Order one(Long id) {
        return jdbc.queryForObject("SELECT * FROM orders WHERE id = ?", Order.class, id);
    }
}
