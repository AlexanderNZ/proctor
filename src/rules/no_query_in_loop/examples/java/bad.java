// Code that D1 no-query-in-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

package com.example.orders;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.Arrays;
import java.util.Iterator;
import java.util.List;
import java.util.stream.IntStream;
import java.util.stream.Stream;
import jakarta.persistence.EntityManager;
import org.neo4j.driver.Driver;
import org.neo4j.driver.Session;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.jdbc.core.simple.JdbcClient;

class OrderService {
    private final OrderRepository orders;
    private final CustomerRepo customers;
    private final LineDao lines;
    private final Repository<Invoice> invoices;
    private final CrudRepository<Order, Long> crud;
    private final com.example.data.ShipmentRepository shipments;

    void forBody(List<Long> ids) {
        for (int i = 0; i < ids.size(); i++) {
            orders.findById(ids.get(i)); // proctor: expect
        }
    }

    void enhancedForBody(List<Long> ids) {
        for (Long id : ids) {
            this.orders.findById(id); // proctor: expect
        }
    }

    void whileBody(Iterator<Long> it) {
        while (it.hasNext()) {
            customers.fetchByCode(it.next()); // proctor: expect
        }
    }

    void doBody(Iterator<Long> it) {
        do {
            lines.loadFor(it.next()); // proctor: expect
        } while (it.hasNext());
    }

    void bodyWithNoBraces(List<Long> ids) {
        for (Long id : ids) invoices.readOne(id); // proctor: expect
    }

    void eachReadWord(List<Long> ids) {
        for (Long id : ids) {
            orders.findAllByCustomer(id); // proctor: expect
            orders.fetchLines(id); // proctor: expect
            orders.loadOne(id); // proctor: expect
            orders.readTotals(id); // proctor: expect
            orders.queryByStatus(id); // proctor: expect
            orders.searchByText(id); // proctor: expect
            orders.listForCustomer(id); // proctor: expect
            orders.streamAllByCustomer(id); // proctor: expect
            orders.countByCustomer(id); // proctor: expect
            orders.existsByCustomer(id); // proctor: expect
            orders.getById(id); // proctor: expect
            orders.getAllForCustomer(id); // proctor: expect
            orders.getOneByNumber(id); // proctor: expect
            orders.FINDONE(id); // proctor: expect
        }
    }

    void eachRepositoryType(List<Long> ids) {
        for (Long id : ids) {
            crud.findById(id); // proctor: expect
            shipments.findByOrder(id); // proctor: expect
        }
    }

    void forEachLambda(List<Long> ids) {
        ids.forEach(id -> orders.findById(id)); // proctor: expect
    }

    void forEachLambdaWithABlock(List<Long> ids) {
        ids.forEach(id -> {
            orders.findById(id); // proctor: expect
        });
    }

    void streamMap(List<Long> ids) {
        ids.stream().map(id -> orders.findById(id)).toList(); // proctor: expect
    }

    void parallelStreamFlatMap(List<Long> ids) {
        ids.parallelStream().flatMap(id -> orders.streamLines(id)).toList(); // proctor: expect
    }

    void streamFilter(List<Long> ids) {
        ids.stream().filter(id -> orders.existsById(id)).toList(); // proctor: expect
    }

    void streamMatches(List<Long> ids) {
        ids.stream().anyMatch(id -> orders.existsById(id)); // proctor: expect
        ids.stream().allMatch(id -> orders.existsById(id)); // proctor: expect
        ids.stream().noneMatch(id -> orders.existsById(id)); // proctor: expect
    }

    void otherStreamStarts(Long[] ids) {
        Stream.of(ids).map(id -> orders.findById(id)).toList(); // proctor: expect
        Arrays.stream(ids).map(id -> orders.findById(id)).toList(); // proctor: expect
        IntStream.range(0, 10).mapToObj(i -> i).map(i -> orders.findByIndex(i)).toList(); // proctor: expect
    }

    void streamAfterOtherSteps(List<Long> ids) {
        ids.stream().distinct().sorted().map(id -> orders.findById(id)).toList(); // proctor: expect
    }

    void methodReferenceInAStream(List<Long> ids) {
        ids.stream().map(orders::findById).toList(); // proctor: expect
    }

    void methodReferenceInForEach(List<Long> ids) {
        ids.forEach(this.orders::findById); // proctor: expect
    }

    void lambdaInsideALoop(List<Long> ids) {
        for (Long id : ids) {
            orders.findById(id).ifPresent(order -> lines.findByOrder(order)); // proctor: expect
        }
    }

    void readInsideALambdaInsideALoop(List<Long> ids) {
        for (Long id : ids) {
            run(() -> orders.findById(id)); // proctor: expect
        }
    }

    void chainOverManyLines(List<Long> ids) {
        for (Long id : ids) {
            orders
                .findById(id) // proctor: expect
                .orElseThrow();
        }
    }

    void nestedLoops(List<List<Long>> groups) {
        for (List<Long> group : groups) {
            for (Long id : group) {
                orders.findById(id); // proctor: expect
            }
        }
    }

    void headerOfAnInnerLoop(List<Long> customerIds) {
        for (Long customer : customerIds) {
            for (Order order : orders.findByCustomer(customer)) { // proctor: expect
                handle(order);
            }
        }
    }

    void deprecatedGetById(List<Long> ids) {
        for (Long id : ids) {
            orders.getById(id); // proctor: expect
        }
    }
}

// Mark 2: the read calls of the database libraries. Each one counts because the file imports its
// library, and each runs once for each pass of a loop.
class LibraryReads {
    private final JdbcTemplate jdbc;
    private final JdbcClient client;
    private final EntityManager em;

    void jdbcReads(List<Long> ids, Statement stmt) throws Exception {
        for (Long id : ids) {
            stmt.executeQuery("SELECT * FROM orders"); // proctor: expect
            stmt.execute("SELECT * FROM orders"); // proctor: expect
            stmt.executeQuery(ORDERS); // proctor: expect
        }
    }

    void springJdbcReads(List<Long> ids) {
        for (Long id : ids) {
            jdbc.query("SELECT * FROM orders", mapper); // proctor: expect
            jdbc.queryForObject("SELECT * FROM orders", Order.class); // proctor: expect
            jdbc.queryForList("SELECT * FROM orders"); // proctor: expect
            jdbc.queryForMap("SELECT * FROM orders"); // proctor: expect
            jdbc.queryForRowSet("SELECT * FROM orders"); // proctor: expect
            jdbc.queryForStream("SELECT * FROM orders", mapper); // proctor: expect
        }
    }

    void jpaReads(List<Long> ids) {
        for (Long id : ids) {
            em.createQuery("SELECT o FROM Order o").getResultList(); // proctor: expect
            em.createQuery("SELECT o FROM Order o").getSingleResult(); // proctor: expect
            em.createQuery("SELECT o FROM Order o").getSingleResultOrNull(); // proctor: expect
            em.createNativeQuery("SELECT * FROM orders").getResultStream(); // proctor: expect
            em.find(Order.class, id); // proctor: expect
        }
    }

    void neo4jReads(List<Long> ids, Session session, Driver driver) {
        for (Long id : ids) {
            session.run("MATCH (o:Order) RETURN o"); // proctor: expect
            driver.executableQuery("MATCH (o:Order) RETURN o").execute(); // proctor: expect
        }
    }

    // The two-statement form: the read is the call that runs the statement, once.
    void prepareThenRun(List<Long> ids, Connection conn) throws Exception {
        for (long id : ids) {
            try (PreparedStatement ps = conn.prepareStatement("SELECT * FROM orders WHERE id = ?")) {
                ps.setLong(1, id);
                try (ResultSet rs = ps.executeQuery()) { // proctor: expect
                    handle(rs);
                }
            }
        }
    }

    // A chain gives one finding, at its read.
    void oneFindingForOneChain(List<Long> ids) {
        for (Long id : ids) {
            client.sql("SELECT * FROM orders WHERE id = :id").param("id", id).query(Order.class).list(); // proctor: expect
        }
    }

    void chainOverManyLines(List<Long> ids) {
        for (Long id : ids) {
            em.createQuery("SELECT o FROM Order o")
                .setParameter("id", id)
                .getResultList(); // proctor: expect
        }
    }

    // A lock is a read: `FOR UPDATE` and `FOR NO KEY UPDATE` are not writes.
    void lockingReads(List<Long> ids) {
        for (Long id : ids) {
            jdbc.queryForList("SELECT * FROM orders WHERE id = 1 FOR UPDATE"); // proctor: expect
            jdbc.queryForList("SELECT * FROM orders WHERE id = 1 FOR NO KEY UPDATE"); // proctor: expect
        }
    }

    // `MATCH(..)` and `(SELECT ..)` start with a keyword.
    void textsThatStartWithAKeyword(List<Long> ids, Session session) {
        for (Long id : ids) {
            session.run("MATCH(n:Person) RETURN n"); // proctor: expect
            session.run("OPTIONAL MATCH (n:Person) RETURN n"); // proctor: expect
            jdbc.queryForList("(SELECT id FROM a) UNION (SELECT id FROM b)"); // proctor: expect
            jdbc.queryForList("with t as (select 1) select * from t"); // proctor: expect
        }
    }

    void insideALambdaInsideALoop(List<Long> ids) {
        for (Long id : ids) {
            run(() -> jdbc.queryForList("SELECT * FROM orders")); // proctor: expect
        }
    }

    void insideAStream(List<Long> ids) {
        ids.stream().map(id -> jdbc.queryForObject("SELECT * FROM orders", Order.class)).toList(); // proctor: expect
    }

    void limitOfOneRowIsNotAPage(List<Long> ids) {
        for (Long id : ids) {
            jdbc.queryForList("SELECT * FROM orders LIMIT 1"); // proctor: expect
        }
    }
}
