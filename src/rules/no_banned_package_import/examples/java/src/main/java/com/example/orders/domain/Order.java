package com.example.orders.domain;

import java.util.List;
import jakarta.persistencex.Foo;
import org.springframeworkx.Foo;
import org.springframework.stereotype.Service; // proctor: expect
import org.springframework.web.bind.annotation.GetMapping; // proctor: expect
import static org.springframework.util.Assert.notNull; // proctor: expect
import jakarta.persistence.*; // proctor: expect
import jakarta.persistence.Entity; // proctor: expect
import static jakarta.persistence.Persistence.createEntityManagerFactory; // proctor: expect
import org.hibernate; // proctor: expect

// import org.springframework.stereotype.Component;

// A name written in full with no import is not read, by design.
@jakarta.persistence.Entity
public class Order {
    String note = "import org.springframework.stereotype.Service;";
}
