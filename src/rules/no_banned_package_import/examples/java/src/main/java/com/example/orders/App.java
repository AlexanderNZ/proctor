package com.example.orders;

// A file in no layer: no list applies to it. It also keeps each entry of the lists alive, as
// the design asks: an entry must match an import somewhere in the repository.
import jakarta.persistence.Entity;
import javax.servlet.http.HttpServlet;
import org.hibernate.Session;
import org.springframework.boot.SpringApplication;
import org.springframework.web.bind.annotation.GetMapping;

public class App {}
