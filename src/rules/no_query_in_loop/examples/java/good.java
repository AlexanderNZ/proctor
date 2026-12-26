// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled.

package com.example.orders;

import static org.mockito.BDDMockito.given;
import static org.mockito.Mockito.when;

import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import org.springframework.data.domain.PageRequest;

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
