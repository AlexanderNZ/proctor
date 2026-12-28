// H1 no-stack-trace-in-response, in Java: the stack form of a caught error inside a response call.
// Each line that must be flagged ends with the expect marker. The marker is on the line where the
// stack form starts.
package com.example.orders.web;

import java.io.IOException;
import java.io.PrintWriter;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import javax.servlet.http.HttpServletResponse;
import javax.ws.rs.core.Response;
import org.apache.commons.lang3.exception.ExceptionUtils;
import org.springframework.http.HttpStatus;
import org.springframework.http.ProblemDetail;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.ExceptionHandler;
import org.springframework.web.server.ResponseStatusException;
import com.google.common.base.Throwables;

class OrderController {
    private final OrderService orders;

    OrderController(OrderService orders) {
        this.orders = orders;
    }

    // The stack form, in each response call of the table.

    ResponseEntity<Object> body(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(e.getStackTrace()); // proctor: expect
        }
    }

    ResponseEntity<Object> bodyInAMap(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.internalServerError()
                    .header("X-Reason", "failed")
                    .body(Map.of("error", "failed", "trace", e.getStackTrace())); // proctor: expect
        }
    }

    ResponseEntity<Object> okWithTheTrace(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.ok(e.getStackTrace()); // proctor: expect
        }
    }

    ResponseEntity<Object> newResponseEntity(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return new ResponseEntity<>(e.getStackTrace(), HttpStatus.INTERNAL_SERVER_ERROR); // proctor: expect
        }
    }

    ProblemDetail problemDetail(long id) {
        try {
            orders.find(id);
            return null;
        } catch (RuntimeException e) {
            return ProblemDetail.forStatusAndDetail(HttpStatus.INTERNAL_SERVER_ERROR, ExceptionUtils.getStackTrace(e)); // proctor: expect
        }
    }

    ProblemDetail setDetail(long id) {
        try {
            orders.find(id);
            return null;
        } catch (RuntimeException e) {
            ProblemDetail detail = ProblemDetail.forStatus(HttpStatus.INTERNAL_SERVER_ERROR);
            detail.setDetail(ExceptionUtils.getFullStackTrace(e)); // proctor: expect
            return detail;
        }
    }

    void statusException(long id) {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            throw new ResponseStatusException(HttpStatus.INTERNAL_SERVER_ERROR, Throwables.getStackTraceAsString(e)); // proctor: expect
        }
    }

    void writerWrite(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            response.getWriter().write(ExceptionUtils.getStackTrace(e)); // proctor: expect
        }
    }

    void writerPrint(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            response.getWriter().print(ExceptionUtils.getStackTrace(e)); // proctor: expect
        }
    }

    void writerPrintln(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            response.getWriter().println(Throwables.getStackTraceAsString(e)); // proctor: expect
        }
    }

    void sendError(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            response.sendError(500, ExceptionUtils.getStackTrace(e)); // proctor: expect
        }
    }

    Response jaxRs(long id) {
        try {
            return Response.ok(orders.find(id)).build();
        } catch (RuntimeException e) {
            return Response.status(500).entity(e.getStackTrace()).build(); // proctor: expect
        }
    }

    // The printed stack trace is the response call by itself.

    void printToTheWriter(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            e.printStackTrace(response.getWriter()); // proctor: expect
        }
    }

    void printToTheStream(HttpServletResponse response, long id) throws IOException {
        try {
            orders.find(id);
        } catch (RuntimeException e) {
            e.printStackTrace(new PrintWriter(response.getOutputStream())); // proctor: expect
        }
    }

    // The bare error as a JSON body: Jackson writes its stack trace.

    ResponseEntity<Object> bareInBody(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(e); // proctor: expect
        }
    }

    ResponseEntity<Object> bareInAMapOf(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(Map.of("error", e)); // proctor: expect
        }
    }

    ResponseEntity<Object> bareInAMapEntry(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(Map.entry("error", e)); // proctor: expect
        }
    }

    ResponseEntity<Object> bareInAListOf(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(List.of(e)); // proctor: expect
        }
    }

    ResponseEntity<Object> bareInASingletonMap(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.status(500).body(Collections.singletonMap("error", e)); // proctor: expect
        }
    }

    ResponseEntity<Object> bareInOk(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return ResponseEntity.ok(e); // proctor: expect
        }
    }

    ResponseEntity<Object> bareInNew(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException e) {
            return new ResponseEntity<>(e, HttpStatus.INTERNAL_SERVER_ERROR); // proctor: expect
        }
    }

    Response bareInJaxRs(long id) {
        try {
            return Response.ok(orders.find(id)).build();
        } catch (RuntimeException e) {
            return Response.status(500).entity(e).build(); // proctor: expect
        }
    }

    // The kinds of caught error.

    ResponseEntity<Object> multiCatch(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (IllegalStateException | IllegalArgumentException failure) {
            return ResponseEntity.status(500).body(failure.getStackTrace()); // proctor: expect
        }
    }

    ResponseEntity<Object> nestedCatch(long id) {
        try {
            return ResponseEntity.ok(orders.find(id));
        } catch (RuntimeException outer) {
            try {
                orders.rollback(id);
            } catch (RuntimeException inner) {
                return ResponseEntity.status(500).body(outer.getStackTrace()); // proctor: expect
            }
            return null;
        }
    }

    @ExceptionHandler(Exception.class)
    ResponseEntity<Object> handlerOfException(Exception ex) {
        return ResponseEntity.status(500).body(ex.getStackTrace()); // proctor: expect
    }

    @ExceptionHandler
    ResponseEntity<Object> handlerOfThrowable(Throwable problem) {
        return ResponseEntity.status(500).body(ExceptionUtils.getStackTrace(problem)); // proctor: expect
    }

    @ExceptionHandler(OutOfMemoryError.class)
    ResponseEntity<Object> handlerOfAnError(OutOfMemoryError oom, HttpServletResponse response) {
        return ResponseEntity.status(500).body(oom.getStackTrace()); // proctor: expect
    }

    @org.springframework.web.bind.annotation.ExceptionHandler(IOException.class)
    ResponseEntity<Object> handlerWithTheFullName(java.io.IOException ex) {
        return ResponseEntity.status(500).body(ex.getStackTrace()); // proctor: expect
    }
}
