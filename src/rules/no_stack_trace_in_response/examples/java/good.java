// H1 no-stack-trace-in-response, in Java: code that the rule leaves alone.
package com.example.orders.web;

import java.io.IOException;
import java.util.Map;
import javax.servlet.http.HttpServletResponse;
import org.apache.commons.lang3.exception.ExceptionUtils;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.ExceptionHandler;
import org.springframework.web.server.ResponseStatusException;

class OrderController {
    private static final Logger log = LoggerFactory.getLogger(OrderController.class);

    private final OrderService orders;

    OrderController(OrderService orders) {
        this.orders = orders;
    }

    // The message, a fixed text and the code are what a response may hold.

    ResponseEntity<Object> message(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(e.getMessage());
        }
    }

    ResponseEntity<Object> toStringHasNoStack(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(e.toString());
        }
    }

    ResponseEntity<Object> fixedText(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            log.error("could not load the order", e);
            return ResponseEntity.status(500).body(Map.of("error", "could not load the order", "code", "ORDER_500"));
        }
    }

    ResponseEntity<Object> messageInAMap(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.ok(Map.of("error", e.getMessage()));
        }
    }

    // A stack form that goes to a log, and not to a response.

    void toTheLog(long id) {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            log.error(ExceptionUtils.getStackTrace(e));
            System.out.println(ExceptionUtils.getStackTrace(e));
            e.printStackTrace();
            e.printStackTrace(System.err);
        }
    }

    void printlnOnAnythingButTheWriter(long id) {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            System.out.println(ExceptionUtils.getStackTrace(e));
            System.err.println(e.getStackTrace());
        }
    }

    // One exception's stack trace copied to another is not a response.

    void copiesTheStack(long id) {
        try {
            orders.find(id);
        } catch (RuntimeException cause) {
            IllegalStateException wrapped = new IllegalStateException("could not load the order");
            wrapped.setStackTrace(cause.getStackTrace());
            throw wrapped;
        }
    }

    // The bare error where Jackson does not write it.

    void causeOfAStatusException(long id) {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            throw new ResponseStatusException(HttpStatus.INTERNAL_SERVER_ERROR, "could not save", e);
        }
    }

    void bareErrorPrintedByTheWriter(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            response.getWriter().print(e);
            response.sendError(500, e.toString());
        }
    }

    ResponseEntity<Object> bareErrorIsNotTheFirstArgument(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return new ResponseEntity<>("failed", HttpStatus.valueOf(e.hashCode()));
        }
    }

    ResponseEntity<Object> bareErrorAsTheSecondArgument(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return new ResponseEntity<>("failed", e);
        }
    }

    // A name that the catch did not bind, and a response outside the catch.

    ResponseEntity<Object> anotherName(long id, Throwable other) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(other.getStackTrace());
        }
    }

    ResponseEntity<Object> aParameterThatIsNotCaught(Exception ex) {
        return ResponseEntity.status(500).body(ex.getStackTrace());
    }

    ResponseEntity<Object> theResponseIsAfterTheCatch(long id) {
        StackTraceElement[] trace = null;
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            trace = e.getStackTrace();
        }
        return ResponseEntity.status(500).body(trace);
    }

    ResponseEntity<Object> theCatchIsInsideTheResponse(long id) {
        return ResponseEntity.status(500).body(findOrTrace(() -> {
            try {
                return orders.find(id);
            } catch (RuntimeException e) {
                return e.getStackTrace().length;
            }
        }));
    }

    ResponseEntity<Object> theStackFormIsNotAnArgumentOfTheResponse(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(e.getStackTrace().length > 0 ? 500 : 503).build();
        }
    }

    // A handler that takes an error and sends a fixed text.

    @ExceptionHandler(Exception.class)
    ResponseEntity<Object> fixedHandler(Exception ex) {
        log.error("request failed", ex);
        return ResponseEntity.status(500).body(Map.of("error", "request failed"));
    }

    // A method that has an exception parameter and no `@ExceptionHandler` is not an error handler.

    ResponseEntity<Object> notAHandler(Exception ex) {
        return ResponseEntity.status(500).body(ex.getStackTrace());
    }

    // The type of the parameter must be an exception type.

    @ExceptionHandler
    ResponseEntity<Object> handlerOfSomethingElse(String text) {
        return ResponseEntity.status(500).body(text.getBytes());
    }

    // The words in a comment and in a string: ResponseEntity.ok(e.getStackTrace()).

    String words() {
        return "ResponseEntity.ok(e.getStackTrace())";
    }
}
