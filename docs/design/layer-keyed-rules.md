# Design: a layer's role, and M1

Status: **accepted** 2026-12-26, for the book-rules work ([overview](book-rules.md)). The maintainer took the recommended answer to each question (§ Questions for the maintainer) It adds no dependency.

The rules of the `layers` pack read the import graph. Some rules worth having don't care what a file imports: they care which layer the file is in, because the same code is fine in one layer and a defect in another. This design gives the layer map a way to say what a layer *is*, a `role`, and adds the first rule that keys on one: M1 `no-public-setter-on-value-equal-class`, a value object in the domain that other code can change. It goes in a new pack, `domain-model`, at `flagged`.

**It builds on [layers](layers.md) and [packs](packs.md).** What the layer map is, what a pack, an edition and a trial are, and what happens to a rule that would see nothing are decided there, and this document doesn't repeat them. The research also keyed a stack-trace rule on a `web` layer. That rule keys on response calls instead, and has its own design: [a stack trace in a response](stack-trace-in-response.md).

## The problem

`Money` compares by its amount and currency. It also has `setAmount`. Put a `Money` in a `HashSet`, call `setAmount`, and `contains` says it isn't there: it sits in the bucket of its old hash code, where no lookup will look. Or two orders share one `Money`, one changes it, and both have changed. Both bugs pass every test that doesn't share a value. *Implementing Domain-Driven Design* (Vernon, "Chapter 6 Value Objects"):

> you should still not design Value Objects with full JavaBean capabilities that would allow their state to be initialized through public setters. That would violate their essential Value immutability characteristic.

and ("Keeping Values Immutable"): "Since all setter methods in a Value Object are always private scope, there is no opportunity for attributes to be exposed to mutation by consumers." *Domain-Driven Design* (Evans, "Special Cases: When to Allow Mutability"): "Whether you will be sharing or not, design VALUE OBJECTS as immutable when you can."

**Why only in the domain.** The hash-map bug can happen in any layer, which is why IntelliJ IDEA and ReSharper check for it everywhere (§ Existing linters). The reason to keep M1 in the domain is its false alarms. Outside the domain, classes with equality and setters are mostly correct by their trade: Lombok `@Data` DTOs in the web layer, ORM rows in persistence, form models in a front end. They're made to be filled field by field. In the domain, the books say a class that compares by value is a value, and a value doesn't change. So M1 needs to know which layer is the domain, and that's why proctor needs a way to say so. (The monorepo below can't size the classes the restriction avoids: it has no `equals` outside its domain, and no Lombok.)

## Before and after

**Before.** A value object with a setter is a finding of no rule.

**After.** Once a repository has switched `domain-model` on:

```
src/main/java/com/example/orders/domain/Money.java:23:5: flagged M1[no-public-setter-on-value-equal-class] this class compares by value, and this setter or field lets other code change it; fix: set every field in the constructor, and return a new value instead of changing this one
```

M1 needs nothing new in a repository whose domain layer is named `domain`. A repository that calls it something else says so once:

```toml
[layers.model]
paths = ["src/main/java/com/example/orders/model/**"]
may-import = []
role = "domain"
```

## How a rule names its layer

### Four places the name could live

| | A key on the rule | A key on the pack line | **A key on the layer (`role`)** | The layer's name only |
|---|---|---|---|---|
| How it's written | `[rules] no-public-setter-on-value-equal-class = { level = "flagged", layers = ["model"] }` | `domain-model = { level = "flagged", reviewed = 1, domain = ["model"] }` | `role = "domain"` in `[layers.model]` | the layer must be named `domain` |
| A rule turned on by its pack | has no `[rules]` line to hold the key, so needs a second table of rule settings | reads the pack line | reads the map, the same as by `[rules]` | reads the map |
| A rule turned on by `[rules]` alone | reads its own line | has no pack line, so has no key | reads the map | reads the map |
| Two domain layers (`orders-domain`, `billing-domain`) | a list in each rule | a list | the key on each | can't: one layer per name |
| The next rule that keys on the domain | repeats the list | reads the same list, if it's in the same pack | reads the same key | reads the same name |
| Where a reviewer sees "this layer is our domain" | away from the layer | away from the layer | in the layer's own table, beside `may-import` and `banned-packages` | in the name |
| Cost | `[rules]` values stop being one level word, for every reader of the file | a fact about a layer kept outside the map | one optional key | a rename of the layer and its `may-import` entries |

The third column wins. Whether a layer is the domain is a fact about the layer, so it goes where the map holds the other facts about the layer: what it may import and which packages it bans. Every later rule that keys on the domain (the research found three more candidates) reads the same fact, whichever way the repository turned it on.

### The `role` key

```toml
[layers.model]
paths = ["src/model/**"]
may-import = ["shared"]
role = "domain"
```

- **`role`** is optional. Its value is one word from a list that proctor holds. This design adds one word: `domain`. A later design that adds a rule keyed on another kind of layer adds its word.
- **One word, not a list.** The roles proctor knows name kinds of layer that exclude each other: a domain, and later perhaps the web edge. A layer that is both is what layering exists to prevent. A list later would be a change to the file's format, so question 3 asks it now.
- **Several layers may share a role.** A modular monolith with `orders-domain` and `billing-domain` gives each `role = "domain"`, and M1 checks both.
- **The default is the name, and it only adds.** A layer is the domain when it has `role = "domain"`, or when it's named `domain`, in any letter case, and has no `role` key. A key on one layer never changes what another layer is: adding `role = "domain"` to `billing-domain` leaves a layer named `domain` checked. A layer named `domain` that isn't the domain is renamed; the repository owns the name. The letter case follows the draft's naming mark, which matches a folder name in any case (layers.md § Bootstrapping), because C# folders are usually `Domain/`.
- **What the draft gives.** `proctor layers draft` names each layer after its folder. A repository with one source root and a `domain/` folder gets a layer `domain`, and M1's need is met with no key to learn. With two roots that each have `domain/`, the draft names them `orders-domain` and `billing-domain`, the default finds neither, and a rule that asks for the domain stops the run with the error below, which says what to write. C# isn't drafted, so a C# map is written by hand.
- **A role-keyed rule runs on the checked files of the layers that have its role,** and on nothing else. Files in no layer, and files that `check.exclude` skips, aren't read by it.

Two rows join "The map itself" in [layers](layers.md) § When the map is wrong. Each stops `proctor check` with exit code 2, whether or not a rule reads roles:

| What's wrong | Why it's an error, not a shrug |
|---|---|
| A `role` that isn't one word proctor knows | `role = "domian"` would quietly leave the domain unchecked |
| A `role` that isn't text | As for every other key of a layer |

### When no layer has the role

Two rows join "A rule that would see nothing" in [layers](layers.md):

| What's wrong | Why |
|---|---|
| A rule keyed on a role runs, and no layer has that role: there's no `[layers]`, or no layer with the key and none named after the role | Nothing to check. The message names the rule and the role, and says what meets the need: `no-public-setter-on-value-equal-class runs, and no layer is the domain: name a layer domain, or give one role = "domain"` |
| A rule keyed on a role runs, and `check.exclude` skips every file of the layers that have the role | The same: the role is there, and nothing in it is read. The message names the rule, the role and `check.exclude` |

A domain whose files are all in languages the rule has no pattern for isn't an error. A Rust-only domain gets nothing from M1, and that's the claim, not a blind spot: the problem M1 checks for doesn't exist in Rust (below).

Both rows follow the rule the layers design set. They stop the run only for a rule the repository asked for: named in `[rules]`, or in a pack that's on and reviewed at or after the rule's edition. A rule on trial never stops the run (packs.md). A role-keyed rule on trial with no layer of its role doesn't run, and prints the "waiting" line, after the pack's trial note, in the same words as the error:

```
proctor: domain-model: <slug> is on trial and isn't running yet; it needs a layer named domain, or one with role = "domain"
```

As in packs.md, it isn't printed with `--format agent`. The line's form is in `src/boundary.rs`, for boundary rules only. M1 is edition 1 of its pack (§ M1's pack), so it's never on trial, and no ticket here builds the line for a role-keyed rule. The first role-keyed rule at edition 2 or later builds it.

## M1 `no-public-setter-on-value-equal-class`

**The rule in one line:** in the domain layer, a class with its own equality has a setter or a writable field that code outside the class can use. Recommended level: `flagged`. Pack: `domain-model`, a new pack, at edition 1 (§ M1's pack). Languages: Java, TypeScript, TSX and C#. Rust has no pattern (below). It runs only on the checked files of the layers that have the role `domain` (§ How a rule names its layer).

### Flagged and not flagged

A class **has its own equality** when its body declares it, or the language gives it:

| Language | Has its own equality | Doesn't |
|---|---|---|
| Java | a method `equals` with one parameter; Lombok's `@Data` or `@EqualsAndHashCode` on the class | equality from a base class; a `record`, which has no setter and no writable field, so it can't be a finding; an `enum`; an `interface` |
| C# | an `override` of `Equals` or `GetHashCode`; `IEquatable<..>` in its base list; an `override` of `GetEqualityComponents` (the common `ValueObject` base class); a `record`, also `record class` and `record struct`, whose equality the language writes | equality from a base class, other than `GetEqualityComponents`; a `struct` with no equality of its own |
| TypeScript and TSX | a method named `equals` | equality from a base class |

In such a class, each **member that code outside the class can use to change it** is a finding:

| Language | Flagged | Not flagged |
|---|---|---|
| Java | a method that isn't `private`, whose name is `set` and a capital letter, with a parameter; a field that isn't `private`, `final` or `static`; Lombok's `@Setter` on the class or on a field, also a `private` field, since the setter it writes is `public`; `@Data` on a class with a field that isn't `final` or `static` (Lombok writes it a setter) | a `private` setter; a `final` field; `@Value`; `@Setter(AccessLevel.PRIVATE)` and `AccessLevel.NONE`; a method that returns a new instance (`withAmount`) |
| C# | a property that is `public` or `internal` with a `set` accessor that isn't `private`, `protected` or `private protected`; a field that is `public` or `internal` and isn't `readonly`, `const` or `static`; a positional `record struct` that isn't `readonly`, whose properties the compiler writes with `set` (from general knowledge) | an `init` accessor; a `private set`; a `readonly` field; a positional `record` (`record class`) or `readonly record struct`, whose properties are `init` |
| TypeScript and TSX | a `set` accessor; a property, also a constructor parameter property (`constructor(public amount: number)`), with no `readonly`; a method whose name is `set` and a capital letter. In each case, not `private`, `protected`, `static` or a `#name` | `readonly`; `private`; `#amount` |

**Where a finding starts.** At the setter, the field or the property. A positional `record struct` declares no property, so its finding starts at the declaration. Lombok's `@Data` and a class-level `@Setter` give one finding, at the annotation, however many fields they write setters for, because the annotation is the one thing to change. A field's own `@Setter` gives one finding at the field. The fingerprint holds the matched text, as C1's does.

**The class must be the nearest one.** A member counts for the class whose body holds it directly, so a `Builder` with setters nested inside a value class isn't a finding of the value class. In the YAML that's a chain of `inside` with no `stopBy`, one step at a time. For a field, a property, a setter or an accessor: the member, then the class body, then the class. For a TypeScript constructor parameter property, which sits deeper: the parameter, then the parameter list, then the constructor, then the class body, then the class. A wider `stopBy` would reach a class around the nested one, which is the `Builder` problem again.

### An entity isn't a value

An entity has equality too, by its identity, and its other fields change by design. Its setters are its behaviour, and the rule would cry wolf on each one. So a class whose equality covers only its identity is an entity, and is skipped.

An **id name** is a name or a member access whose last name is `id`, `ID`, `_id`, or a name that ends in `Id` or `ID` (`orderId`, `userID`), or a getter call whose method is `getId` or ends in `Id` (`getOrderId()`), whatever the receiver: `id`, `this.id`, `other.id`, `that.getId()`. In C#, `Id` and a name that ends in `Id` or `ID`, in the same way.

**The skip reads the hash code first, and `equals` when there's none.** A hash code is one expression that lists what equality covers. An `equals` body is a run of type tests, casts and null checks around its comparisons, so it's the harder of the two to read. The findings proposed reading `equals` alone; the hash code is the more exact source when it's there.

| Language | Skipped as an entity |
|---|---|
| Java | a `hashCode` that hashes one id name: `return x.hashCode();`, `return x != null ? x.hashCode() : 0;`, `return Objects.hash(x);` or `return Objects.hashCode(x);`. A `hashCode` that reads no member at all (`return getClass().hashCode();`, `return 31;`), with an `equals` whose comparisons are all of id names. With no `hashCode`, an `equals` whose comparisons are all of id names. Lombok's `@EqualsAndHashCode(of = "id")`, and `@EqualsAndHashCode(onlyExplicitlyIncluded = true)` with `@EqualsAndHashCode.Include` on one field, whose name is an id name |
| C# | a `GetHashCode` that returns `X.GetHashCode()`, `X?.GetHashCode() ?? 0` or `HashCode.Combine(X)`, with `X` an id name, written with `return` or with `=>`. A `GetHashCode` that reads no member, with an `Equals` whose comparisons are all of id names. With no `GetHashCode`, an `Equals` whose comparisons are all of id names |
| TypeScript and TSX | an `equals` whose comparisons are all of id names, after any guard `if`s: `if (!(other instanceof Order)) return false; return this.id === other.id;` |

"Comparisons are all of id names" means: the body holds **at least one** comparison, and every comparison has an id name on each side. A comparison is `a.equals(b)`, `a.Equals(b)` (C#'s instance form), `Objects.equals(a, b)`, `Equals(a, b)`, `a == b`, `a != b`, `a === b` and `a !== b`. Any other call in the body that takes a member of both objects (`Arrays.equals(digits, o.digits)`, `a.equalsIgnoreCase(b)`, a helper such as `isEqual(this.props, other.props)`) is a comparison that isn't of id names, so the class isn't skipped. A comparison with `null`, `this` or `other`, and a type test, don't count either way. So an `equals` that compares nothing the list knows, or calls a helper, is read as a value's, and its setters are findings: a false alarm at worst, never a silent skip.

A hash of two members (`Objects.hash(orderId, lineId)`) is a composite key, which is a value, and isn't skipped. Changing one in a hash map is the bug this rule is for.

**Why Rust has no pattern.** The two bugs M1 guards against can't happen in safe Rust. A value that two owners share is shared by `&` reference, and nothing can change it through one while the other holds it. A key in a `HashMap` can't be changed in place: the map hands out no `&mut` to its keys. A Rust type that derives `PartialEq` and has `pub` fields is ordinary Rust, and changing it needs `&mut`, which the borrow checker grants to one owner at a time. The one way round, a `Cell` or `RefCell` inside a key, is what clippy's `mutable_key_type` finds. So the problem M1 checks for doesn't exist in Rust, as C1's doesn't, and its explanation says why. That's the existing exception in `docs/foundations.md`.

**Words.**

- Summary: "a domain class that compares by value can be changed by other code, so a copy that someone holds, or a key in a hash map, changes under them".
- Message: "this class compares by value, and this setter or field lets other code change it". Fix: "set every field in the constructor, and return a new value instead of changing this one".
- Agent message: "this domain class compares by value, but code outside it can change it". Agent fix: "make it immutable: set its fields in the constructor, and return a new instance from any change; if it's an entity compared by its identity, or it must change for speed, say so in your report".

**Allowed, from the books:**

- **A private setter.** Vernon uses them inside the class: "I recommend the use of self-delegation and demonstrate its use here with private setters." So `private`, and in C# `init`, are never flagged.
- **A value that must change for speed.** Evans: "there are cases when performance considerations will favor allowing a VALUE OBJECT to be mutable", and then it "*must not* be shared." Vernon: "There are times when a Value Object can be designed as mutable, but the need is usually rare." The answer is an `allow` that says why, on each member.

**False alarms, named:**

- **An entity whose identity isn't an id name** (`code`, `key`, `getSku()`), or whose equality covers its id and a version. The answer is an `allow` that says it's an entity.
- **A class that an ORM or a serialiser fills through setters.** JPA can use fields with no setter, EF Core can map a `private set`, and Jackson and System.Text.Json can use a constructor. Vernon says the ORM works with hidden ones. The answer is to hide the setter, which is the rule's own fix.
- **A builder, a DTO or a test helper with `equals`, in the domain layer.** The answer is to move it out, or an `except` glob for it.

**Missed, by design:**

- **Equality from a base class:** a Java or TypeScript `ValueObject` base class. C#'s `GetEqualityComponents` is the one base-class form the rule reads, because its name says what it is.
- **A C# `partial` class** with its equality in one file and a settable property in another. The rule reads one file at a time, and each file holds half the shape.
- **A method that changes a field but isn't named like a setter:** `rename(..)`, `add(..)`. A pattern can't tell a value's change from an entity's behaviour by its name.
- **A `final` field or a getter that hands out a mutable object,** such as a `List`: the field can't change, and what it holds can.
- **TypeScript values that aren't classes,** such as an object type with no `readonly`.
- **A domain class in a file in no layer, or in a layer that isn't the domain.**
- **An entity skipped as one that also has a setter for its id.** Vernon's identity stability asks for that to be hidden too, and the research kept it out as a weak rule of its own.

**J5 and M1 on one class.** A Java domain class with `equals` and no `hashCode` is a J5 `no-equals-without-hashcode` finding ([rules for one language](language-rules.md)). If its `equals` compares only id names, M1 reads `equals`, skips it as an entity, and adds nothing. If it compares other fields, M1 flags its setters too. Each says a true thing: J5 that the hash code is missing, M1 that the value can change.

**Existing linters** (from general knowledge): IntelliJ IDEA's inspection for a non-final field referenced in `equals()` or `hashCode()`, and ReSharper's for a non-readonly member referenced in `GetHashCode()`, find the hash-map half of the bug in every layer. Error Prone's `@Immutable` checks only classes annotated with it. Lombok's `@Value` makes the right class, and nothing makes anyone use it. clippy's `mutable_key_type` covers Rust's one form. No ESLint rule.

### M1's pack

M1 goes in a new pack, `domain-model`, at edition 1:

| Pack | For | Needs from the repository | Rules |
|---|---|---|---|
| `domain-model` | a repository that models its domain with value objects and entities | `[layers]`, with a layer that is the domain | M1 (edition 1) |

The other choice was `layers` at edition 5. Two reasons against it:

- **The need is the pack's, not the rule's.** `layers` needs a map. M1 needs a map with a domain in it. In `layers`, M1 would be on trial in every repository that uses the pack, and a repository with layers but no domain layer would have to turn M1 off in `[rules]` before it could move `reviewed` to 5, or the run stops. In `domain-model`, a repository with no domain doesn't switch the pack on.
- **It's a different promise.** `layers` is about where code may reach. M1 is about how a domain is modelled. A repository can want its imports checked and not practise DDD's value objects. The research found three more candidates that key on the domain (a mutable domain event, a framework annotation in the domain, a domain class with only setters). If they're designed, they join `domain-model` at editions 2 and up.

This reverses a row of [layers](layers.md) § What's in, and what's out, which lists "A `ddd` pack, and `domain-layer-isolated`" as out. The reason given there was the rule: `domain-layer-isolated` is L1 already. This design doesn't revive that rule, but it does bring back the pack, so question 6 asks for the reversal.

`proctor packs` prints the block after `layers`:

```
domain-model (edition 1): a repository that models its domain with value objects and entities
  needs: [layers], with a layer that is the domain
  here: off
  found: the domain is layer domain
```

`found` names the layers that are the domain, with `, ` between them, in the map's order: `the domain is layers orders-domain, billing-domain`. With no `[layers]`, or no layer that is the domain, it's `nothing found`. It reads the layers' names and `role` keys and nothing else of the map. A `role` that `proctor check` would refuse stops it with exit code 2 and the same error, as a broken `[packs]` table does.

## What it finds today

On the 2,000-file Java and TypeScript monorepo (2026-12-26), read by text search, not by the pattern: **no findings.** The domain layer is 193 Java files. 37 of them hold records, none has a setter, and none has a field that isn't `private`. Six classes have their own `equals`. Three are JPA entities, and each hashes one id name. The other three are values that hash two fields, or one field whose name isn't an id name. So the entity skip sorts all six the right way, and none of them would be a finding anyway.

That's three entities, from one codebase and one code generator's style. It shows the skip isn't wrong there, and no more: the wider list of skip forms comes from the forms that tools generate, not from this count. The monorepo measures no false alarm rate, because it has nothing to find. The level is argued from the shape of the rule, and the first repositories to switch `domain-model` on at `report-only` are where it gets tested.

## How we'll know it works

Through the built binary, as the other rules are tested. Test 8 is the one set of unit tests, and test 10 changes the speed guard:

1. **The example test** passes in Java, TypeScript, TSX and C#, with a marked line for each form in the tables: each kind of equality, each kind of member, `@Data` with two fields that aren't `final` (one finding), a C# `record` with `{ get; set; }`, a positional `record struct` that isn't `readonly`, a C# class with `GetEqualityComponents`, a constructor parameter property in TypeScript, and a composite key that hashes two id names. And three values whose `equals` the skip must not take for an entity's, each with a marked setter: a TypeScript `equals` that compares with `!==` (`if (this.amount !== other.amount) return false; return true;`), a C# `Equals` with the instance form (`return Amount.Equals(other.Amount) && Currency.Equals(other.Currency);`), and a TypeScript `equals` that calls a helper (`return isEqual(this.props, other.props);`).
2. **Near misses:** each "Not flagged" cell, with a positional `record class` and a `readonly record struct`; a class with setters and no equality; a `Builder` with setters nested in a value class; a Java `record`; `@Value`. And one entity for each skip form of each language: `x != null ? x.hashCode() : 0`; `getClass().hashCode()` with an id-only `equals`; `return 31;` with an id-only `equals`; `onlyExplicitlyIncluded` with `@EqualsAndHashCode.Include` on `id`; a C# `GetHashCode() => Id.GetHashCode();`; a TypeScript `equals` with a guard `if`; `_id`, `ID` and `userID`; and a Java `equals` with no `hashCode` that compares only `id`.
3. **The layer decides.** `proctor check` on an example repository with a `domain` and a `web` layer, and the same class in each: only the one in `domain` is a finding, and the exit code follows M1's level. Renamed to `model` with `role = "domain"`: the finding stays. A layer `domain` and a layer `model` that has `role = "domain"`: both are checked. A layer named `Domain`: checked. A file in no layer and a file under `check.exclude`: no finding.
4. **The map.** A `role` of `"domian"`, and a `role` that isn't text, each exit 2 and name the file and the key, with no role-keyed rule on. Ticket 2 adds the same two cases with M1 on. No message says how to switch a rule off.
5. **Would see nothing.** With `domain-model` on and reviewed at 1: no `[layers]` exits 2, and a map with no domain exits 2. With M1 named in `[rules]` and no `domain-model`: a map with no domain exits 2. A domain whose every file `check.exclude` skips exits 2. Each message names the rule and the role. With M1 `off` in `[rules]`, none is an error.
6. **`proctor explain no-public-setter-on-value-equal-class`** prints `pack: domain-model (edition 1); recommended level: flagged`, and says why Rust has no pattern. `proctor explain ddd` lists M1.
7. **`proctor packs`** prints the `domain-model` block after `layers`, with each of its `found` lines, and its snapshot changes with it. A `role` that isn't a known word stops it with exit 2.
8. **The role filter, before M1 exists.** The unit tests of `src/check.rs` already build enabled rules from hand-made `RuleSpec`s. A made-up role-keyed rule there proves that it runs only on files of the layers with its role, that the default by name only adds, and that the two "would see nothing" rows apply to it.
9. **A hook call** with a `role` in the map still reads its gates, and a bad `role` doesn't break a gate.
10. **The speed guard** (`tests/rule_speed.rs`) writes a repository whose whole configuration is one `[rules]` line. For a role-keyed rule, that run would stop with exit 2 (no domain), and the guard fails on a run that ends in an error. So the guard changes: for a role-keyed rule it also writes `[layers.domain]` with `paths = ["<the generated file>"]` and `may-import = []`. Each generated file gains one large value class with `equals`, hundreds of setters and fields, and a nested builder, because M1's check of a member's class runs once for each member, and its cost grows with members times class size.

## Turning it on

Upgrade proctor on every machine and in CI first. An older proctor stops on `role` as an unknown key of a layer, and on `domain-model` as an unknown pack, which is the existing rule doing its job, and the hooks stop with it. Then name the domain (nothing to do if its layer is named `domain`), and add `domain-model = { level = "report-only", reviewed = 1 }`. Read the findings for about a week and raise the level if fewer than one in ten is a false alarm, as packs.md says.

proctor's own repository has no `[layers]` yet and no domain, so it doesn't switch `domain-model` on.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **`role`, and rules that key on it.** The key, its word list with `domain`, the default by name, the two rows of "The map itself", and the key in the list of a layer's permitted keys. The role filter in `check::find`: a rule whose registry entry names a role runs only on the files of the layers that have it. The two rows of "A rule that would see nothing" for such a rule. Tests 4, 8 and 9. A `### Consumer impact` entry in `CHANGELOG.md`: a new key of a layer, which an older proctor refuses | layers 1 (done) |
| 2 | **M1 `no-public-setter-on-value-equal-class`,** in Java, TypeScript, TSX and C#: the rule, its examples, its explanation, the `domain-model` pack at edition 1 and its block in `proctor packs`. Tests 1 to 3 and 5 to 7, test 4 with M1 on, and the speed guard's change (test 10). A `### Consumer impact` entry: a new pack name, which an older proctor refuses, and a new block in `proctor packs` for scripts that read it | 1 |

Ticket 1 holds the engine, so ticket 2 is the rule and its pack. No ticket needs a new dependency.

The coordinator makes these edits when the design is accepted:

- **[Layers](layers.md).** § The layer map gains `role`. "The map itself" gains its two rows, and "A rule that would see nothing" gains its two. The "Out" row about a `ddd` pack gains a pointer here.
- **[Packs](packs.md).** "Not in this design" names the `domain-model` pack, with a pointer here.
- **[Pattern rules](pattern-rules.md).** § What a rule is made of: a pattern rule may name a role, and then runs only on the files of the layers that have it; its examples are a `bad` and a `good` file as usual, and the layer is proven through `proctor check`. § Languages names M1 in Rust beside C1.
- **[The check engine](check-engine.md).** "For the implementer" gains the role of a rule.
- **`docs/foundations.md`, Scope rule 4.** "The layer map: each layer's files, what it may import and which packages it bans" gains "and its role".

## Not in this design

- **A `web` role.** The research keyed a stack-trace rule on one. That rule keys on response calls instead ([a stack trace in a response](stack-trace-in-response.md)). A later rule that needs the web edge adds the word.
- **The other domain candidates** from the research: a mutable domain event, a framework annotation in the domain, a domain class with only setters. Each needs its own argued design. They would join `domain-model`.
- **`proctor layers draft` writing `role`.** The draft names layers after folders, so a `domain/` folder gets the role by the default. A draft that guesses a role for `model/` would be the draft's second opinion.
- **The Python form.** It waits for Python.

## Where the first implementation differs from this text (#128)

The patterns read the syntax tree, so some forms of the tables are narrower or placed differently. Each is a choice of the first implementation, and a change to one is a change to this list.

- **`proctor explain domain-model`, not `proctor explain ddd`.** Test 6 names `ddd`, which is the working name of the pack before the maintainer ruled. The pack is `domain-model`, so `proctor explain domain-model` lists M1, and `proctor explain ddd` is an unknown name.
- **The `found` line lists layers in the order of their names.** The map holds its layers sorted by name, as every message of `proctor check` lists them, so `layers billing-domain, orders-domain` and not the order of the file.
- **Lombok's `@Setter` on a `final` or a `static` field is not a finding.** Lombok writes no setter for either.
- **A hash code that reads no member** is a number (`return 31;`) or the hash code of the class (`getClass().hashCode()`, `GetType().GetHashCode()`). Any other `hashCode` that is not of one id name means that the equality covers more than the identity.
- **Operands that do not count in a comparison:** `null`, `this`, the class of an object (`getClass()`, `GetType()`, `.constructor`), `undefined` and a `typeof` in TypeScript, and the call `ReferenceEquals(..)` in C#. The parameter of `equals` is not one: a pattern cannot tie a name to the parameter.
- **Every other call with an argument in `equals` is a comparison that is not of id names.** The text above counts a call that takes a member of both objects. A pattern cannot tie an argument to a member of each object, so any call with an argument that is not one of the comparisons the list knows counts: `Objects.requireNonNull(o)`, `Hibernate.getClass(o)`, `ArgumentNullException.ThrowIfNull(o)` or a helper such as `assertDefined(other)`. An `equals` of id names with such a call is read as a value's, and its setters are findings: a false alarm, never a silent skip.
- **In Java a finding starts at the first annotation of the member.** The text puts a finding at the setter, the field or the property. A Java member with annotations starts at its first annotation, so the finding starts there, and an `allow` goes on the line above the annotations.
- **A comparison needs a call with no argument to be a getter:** `getId()` and `x.GetOrderId()` are id names, `getId(x)` is not.
- **C#: each `Equals` is read, with or without `override`.** An `Equals(Money other)` of `IEquatable<Money>` decides the skip in the same way as `Equals(object)`. The id names of C# are `Id` and the names that end in `Id` or `ID`, so a lowercase `id` or `_id` is not one there. `protected internal` is read as `protected`.
- **TypeScript and TSX read a `class` declaration.** A class expression (`const A = class { .. }`) and an `abstract class` are missed.
- **The speed guard** writes one value class in the first unit of each generated file: 70 writable fields, 70 setters, an `equals` of 20 comparisons of id names and one other, and a nested builder with 100 setters. A larger class made the rule cost more than four times the median rule, because the skip of an entity reads the body of the class for each member.

## Questions for the maintainer

**Ruled, 2026-12-26.** The maintainer took the recommended answer to each question, and named the new packs `database`, `complexity`, `http` and `domain-model`. The questions stay below as the record of what was asked. Nothing in this design is open.

1. **How does a rule name its layer?** Recommended: a `role` key on the layer (§ Four places the name could live). The other choices: a key on the rule, which needs a second table of rule settings for a rule turned on by its pack; a key on the pack line, which a rule turned on by `[rules]` alone can't read; or the name only, which can't hold two domain layers.
2. **Does the name default only add, or does a key elsewhere take it away?** Recommended: it only adds. A layer named `domain` with no `role` key is the domain, whatever other layers say, so a key on one layer never changes another. The cost: a layer named `domain` that isn't the domain has to be renamed. The other choices: a key elsewhere takes the role from the layer named `domain`, which lets one edit silently stop M1 on a layer nobody touched; or an exit-2 row when a layer named `domain` has no key and another layer has `role = "domain"`, which forces the choice into the map.
3. **`role` as one word, or `roles` as a list?** Recommended: one word, because the roles name kinds of layer that exclude each other. The format is permanent once shipped. The other choice: `roles = ["domain"]` now, in case a layer is ever two kinds.
4. **Is the default name `domain` only, in any letter case?** Recommended: yes, in any case, as the draft's naming mark matches folder names, so a C# `Domain/` folder counts. The other choices: an exact match; also `model` and `entities`, the domain names behind the draft's mark (in a front end, `model` is often a view model); or no default, so every repository writes the key.
5. **Is a domain whose every file `check.exclude` skips an error?** Recommended: yes, the second row of "When no layer has the role". The other choice: no row, as layers.md allows a layer of excluded generated code. Then M1 reads nothing there, and says nothing.
6. **M1's pack: a new `domain-model` pack at edition 1?** Recommended: yes (§ M1's pack). This reverses layers.md's "Out" row for a `ddd` pack. The other choice: `layers` at edition 5, which puts M1 on trial in every repository with layers, and stops the run at `reviewed = 5` in one with no domain.
7. **M1's level: `flagged`?** Recommended: `flagged`. Equality is a proxy for "this is a value", and the entity skip is a guess from names. A person should judge each finding. The other choices: `required`, since Vernon states it as a rule; or `report-only`, until a repository with setters in its domain has been measured.
8. **M1 has no Rust pattern?** Recommended: yes. The borrow checker and `HashMap`'s API rule out both bugs, which is the existing exception for a language where the problem doesn't exist. The other choice: the research's weaker form, a `pub fn set_*(&mut self)` on a type that derives `Hash`, which would flag correct Rust.
9. **The entity skip: the hash code first, then `equals`, with the forms in § An entity isn't a value?** Recommended: yes. The evidence is three entities in one codebase, so the list of forms comes from what IDEs, Lombok and JPA tools generate, and each form has a near miss. The other choices: `equals` alone, as the findings proposed, which is harder to read from a pattern; no skip, so every entity with setters is a finding; or a check that each flagged member is one the equality reads, which needs a setter's name tied to its field's, which a pattern can't do for `setAmount` and `amount`.
10. **The slug `no-public-setter-on-value-equal-class`.** The rule also flags writable fields, and setters that are package-private, `protected` or `internal`, so "public setter" promises less than it does. Slugs are permanent. Recommended: `no-writable-value-equal-class`. The other choice: keep the proposed slug, and say in the explanation that "public" means "usable outside the class".
11. **The code M1** is a working name; the coordinator settles the codes of all the book-rules designs.
