# Structs and schemas across languages and databases

How languages define a type with named fields (a struct, record or class) and make and use an instance of
it; how databases define a table's columns; and how data read in is checked against a schema. Inheritance
and generic types are not covered.

Marked *(tested)*: run on Windows with Windows PowerShell 5.1, Python 3.15, Perl 5.42, Node 26, Rust 1.98
with serde_json, bash 5.3, and SQLite 3.53 through Python. The rest is from each language's documentation.

## The usual form

Each defines a person with a name (text, default empty) and an age (an integer, default 0), and makes one.

```
bash        declare -A p=([name]=claude [age]=30)

PowerShell  class Person {
                [string]$Name = ""
                [int]$Age = 0
            }
            [Person]@{ Name = "claude"; Age = 30 }

Nushell     type Person = record<name: string, age: int>
            def greet [p: Person] { … }
            greet {name: "claude", age: 30}

YSH         var p = {name: 'claude', age: 30}

Python      @dataclass
            class Person:
                name: str = ""
                age: int = 0
            Person(name="claude", age=30)

Perl        use experimental 'class';
            class Person {
                field $name :param = "";
                field $age  :param = 0;
            }
            Person->new(name => "claude", age => 30)

Raku        class Person {
                has Str $.name = "";
                has Int $.age = 0;
            }
            Person.new(name => "claude", age => 30)

Ruby        Person = Data.define(:name, :age) do
                def initialize(name: "", age: 0) = super
            end
            Person.new(name: "claude", age: 30)

Lua         local p = {name = "claude", age = 30}

JavaScript  class Person {
                constructor({ name = "", age = 0 } = {}) { this.name = name; this.age = age }
            }
            new Person({ name: "claude", age: 30 })

TypeScript  interface Person { name: string; age?: number }
            const p: Person = { name: "claude", age: 30 }

Rust        #[derive(Debug, Default, Clone, PartialEq)]
            struct Person { name: String, age: u32 }
            Person { name: "claude".into(), age: 30 }

Go          type Person struct {
                Name string
                Age  int
            }
            Person{Name: "claude", Age: 30}

Swift       struct Person {
                var name: String = ""
                var age: Int = 0
            }
            Person(name: "claude", age: 30)

Kotlin      data class Person(val name: String = "", val age: Int = 0)
            Person(name = "claude", age = 30)

C#          record Person(string Name = "", int Age = 0);
            new Person(Name: "claude", Age: 30)
```

bash, YSH and Lua have no declared fields: the value is a map, and any key can be written. So is a
JavaScript object literal, PowerShell's `[pscustomobject]@{ … }`, a Perl hash and a Nushell record. Batch has
no form; scripts use variable names with a dot (`set person.name=claude`).

## Fields

| | A field | Its type | Its default | A field with no default |
|---|---|---|---|---|
| PowerShell | `[int]$Age = 0` | checked and converted as the script runs | `= value` | the type's empty value: `$null` for a string or an array, `0` for an int *(tested)* |
| Nushell | `age: int` in `record<…>` | checked when the script is parsed | none in the type; the `default` command fills a null | — |
| Python | `age: int = 0` | **not checked** *(tested)* | `= value`; a list or dict needs `field(default_factory=list)` *(tested)* | required; it must come before every field with a default, unless `kw_only=True` *(tested)* |
| Perl | `field $age :param = 0;` | none | `= value`; `//=` also replaces an undef given | required with `:param` *(tested)*; undef without it |
| Raku | `has Int $.age = 0;` | checked as the script runs | `= value` | the type object (`Int`, undefined); `is required` makes it required |
| Ruby | `:age` in `Data.define(:name, :age)` | none | keyword defaults in `initialize` | required |
| JavaScript | `age = 0;` in a class | none | `= value` | `undefined` |
| TypeScript | `age: number;` | checked when compiled, gone at run time | none in an `interface` or `type` | required; `age?: number` may be left out |
| Rust | `age: u32,` | checked when compiled | none; `#[derive(Default)]` and `..Default::default()` | every field must be given *(tested)* |
| Go | `Age int` | checked when compiled | none | the zero value: `""`, `0`, `nil` |
| Swift | `var age: Int = 0` | checked when compiled | `= value` | required |
| Kotlin | `val age: Int = 0`, in the constructor | checked when compiled | `= value` | required |
| C# | `int Age = 0`, in a positional record | checked when compiled | `= value`, a constant only | required |

## Making an instance

| | By name | By position | A field left out | A misspelt name | A wrong type |
|---|---|---|---|---|---|
| PowerShell | `[Person]@{ Name = "claude"; Age = 30 }`; names ignore case *(tested)* | only with a constructor written by hand: `[Person]::new("claude", 30)`; a class whose only constructor takes arguments cannot be cast from a hashtable *(tested)* | its default | error *(tested)* | `"30"` becomes 30; `"thirty"` is an error *(tested)* |
| Python | `Person(name="claude", age=30)` | `Person("claude", 30)`; refused with `kw_only=True` *(tested)* | its default; an error without one | error *(tested)* | **accepted**: `Person(age="thirty")` *(tested)* |
| Perl | `Person->new(name => "claude", age => 30)` | no form: `Person->new("claude", 30)` reads `claude` as a name *(tested)* | its default; an error for a `:param` field without one *(tested)* | error *(tested)* | accepted: no types *(tested)* |
| Raku | `Person.new(name => "claude", age => 30)` | no form: the default `new` takes names only | its default; an error with `is required` | **ignored** | error as the script runs |
| Ruby | `Person.new(name: "claude", age: 30)` | `Person.new("claude", 30)` | its default; an error without one (`missing keyword: :age`) | error | accepted: no types |
| JavaScript | as the constructor is written; usually one object: `new Person({ name: "claude" })` | as the constructor is written | as the constructor is written | **ignored** by the destructuring *(tested)* | accepted *(tested)* |
| TypeScript | an object literal | — | error when compiled, unless marked `?` | error in an object literal; an object held in a variable first passes when it has the fields it must have | error when compiled |
| Rust | `Person { name: "claude".into(), age: 30 }` | only a tuple struct: `Rect(3, 5)` | error when compiled; `..Default::default()` fills the rest *(tested)* | error when compiled *(tested)* | error when compiled |
| Go | `Person{Name: "claude", Age: 30}` | `Person{"claude", 30}`: every field, in order | the zero value; by position, an error | error when compiled | error when compiled |
| Swift | `Person(name: "claude", age: 30)`: labels required, in the declared order | only with an `init` written by hand whose labels are `_` | its default; an error without one | error when compiled | error when compiled |
| Kotlin | `Person(name = "claude", age = 30)`, any order | `Person("claude", 30)`; names may follow positions | its default; an error without one | error when compiled | error when compiled |
| C# | `new Person(Name: "claude", Age: 30)`, any order | `new Person("claude", 30)` | its default; an error without one | error when compiled | error when compiled |

## Using an instance

| | `b = a` | Changing a field | Equal when the fields are | Printed | A method | A method that changes it |
|---|---|---|---|---|---|---|
| PowerShell | shared *(tested)* | `$p.Age = 31`, checked and converted; a misspelt name is an error *(tested)* | no: `-eq` compares identity *(tested)* | a table of its properties | `[string] Greet() { return "hi $($this.Name)" }` *(tested)* | not marked |
| Nushell | copied | `$r \| upsert age 31` gives a new record; with `mut r`, `$r.age = 31` | yes | a table | — | — |
| YSH | shared | `setvar p['age'] = 31` | not stated | `= p` | a `func` taking `self`, in an `Obj`'s prototype | called with `->` (`p->birthday()`) instead of `.`; nothing marks it where it is written |
| Python | shared *(tested)* | `p.age = 31`, not checked; a misspelt name adds an attribute **silently** *(tested)* | yes *(tested)* | `Person(name='claude', age=30)` *(tested)* | `def greet(self): …` | not marked |
| Perl | shared *(tested)* | only inside its methods; `:writer` (5.42) adds a `set_age` method *(tested)* | no: `==` compares identity *(tested)* | `Person=OBJECT(0x…)` *(tested)* | `method greet { "hi $name" }`: fields by name *(tested)* | not marked |
| Raku | shared | only a field marked `is rw`: `$p.age = 31` | yes with `eqv`; `===` compares identity | `.raku` gives `Person.new(name => "claude", age => 30)` | `method greet { "hi $!name" }` | not marked |
| Ruby | shared | none; `p.with(age: 31)` gives a new one | yes | `#<data Person name="claude", age=30>` | `def greet = "hi #{name}"` in the `define` block | none can |
| Lua | shared | `p.age = 31`; a misspelt name adds a key **silently** | no | `table: 0x…` | `function Person:greet() … end`, found through a metatable | not marked |
| JavaScript | shared *(tested)* | `p.age = 31`; a misspelt name adds a property **silently** *(tested)* | no *(tested)* | `Person { name: 'claude', age: 30 }` in Node *(tested)* | `greet() { … }` | not marked |
| TypeScript | shared | a `readonly` field is refused when compiled | no | as JavaScript | as JavaScript | not marked |
| Rust | moved; `.clone()` copies *(tested)* | only through `let mut p` | with `#[derive(PartialEq)]` *(tested)* | with `#[derive(Debug)]`: `Person { name: "claude", age: 30 }` *(tested)* | `fn greet(&self)` in `impl Person` | `fn birthday(&mut self)` |
| Go | copied | `p.Age = 31` | `==` when every field can be compared | `%+v`: `{Name:claude Age:30}` | `func (p Person) Greet() string` | a pointer receiver: `func (p *Person) Birthday()` |
| Swift | copied | only a `var` field of a `var` instance | with `: Equatable` | `Person(name: "claude", age: 30)` | `func greet() -> String` | `mutating func birthday()`; refused on a `let` instance |
| Kotlin | shared | only a `var` field; `p.copy(age = 31)` gives a new one | yes | `Person(name=claude, age=30)` | `fun greet() = "hi $name"` | not marked |
| C# | shared; a `record struct` is copied | none: the fields are init-only; `p with { Age = 31 }` gives a new one | yes | `Person { Name = claude, Age = 30 }` | a method in the record's braces | in a struct, `readonly` marks the methods that do not change it |

## Databases

A table's columns are its fields; each row is an instance.

```
PostgreSQL  CREATE TABLE person (
                id   integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
                name text    NOT NULL DEFAULT '',
                age  integer NOT NULL DEFAULT 0 CHECK (age >= 0)
            );
            INSERT INTO person (name, age) VALUES ('claude', 30);

SQLite      CREATE TABLE person (
                id   INTEGER PRIMARY KEY,
                name TEXT    NOT NULL DEFAULT '',
                age  INTEGER NOT NULL DEFAULT 0 CHECK (age >= 0)
            ) STRICT;

MySQL       CREATE TABLE person (
                id   INT AUTO_INCREMENT PRIMARY KEY,
                name VARCHAR(100) NOT NULL DEFAULT '',
                age  INT NOT NULL DEFAULT 0 CHECK (age >= 0)
            );

Prisma      model Person {
              id   Int    @id @default(autoincrement())
              name String @default("")
              age  Int    @default(0)
            }
            prisma.person.create({ data: { name: "claude", age: 30 } })

MongoDB     db.createCollection("person", { validator: { $jsonSchema: {
                bsonType: "object",
                required: ["name"],
                properties: {
                    name: { bsonType: "string" },
                    age:  { bsonType: "number", minimum: 0 }
                }
            } } })
            db.person.insertOne({ name: "claude", age: 30 })
```

Prisma writes its schema in its own file and makes the SQL tables and a typed client from it. MongoDB stores
any document unless the collection has a validator.

### Adding a row

| | By name | By position | A column left out | A misspelt column | `'30'` for an integer | `'thirty'` for an integer |
|---|---|---|---|---|---|---|
| PostgreSQL | `INSERT INTO person (name, age) VALUES (…)` | `INSERT INTO person VALUES (…)`, in the declared order; fewer values fill the first columns and the rest take their defaults | its default; `NULL` without one; an error when it is also `NOT NULL` | error | 30 | error |
| SQLite | as PostgreSQL | as PostgreSQL, but the count must match *(tested)* | as PostgreSQL *(tested)* | error *(tested)* | 30 *(tested)* | **stored as text** *(tested)*; an error in a `STRICT` table *(tested)* |
| MySQL | as PostgreSQL | as PostgreSQL, but the count must match | as PostgreSQL in strict mode (the default); otherwise `''` or 0 with a warning | error | 30 | an error in strict mode; otherwise **0 with a warning** |
| Prisma | the `data` object | no form | its default; an error for a required field without one | error | error | error |
| MongoDB | the document's keys | no form | allowed, unless listed in `required` | **a new field**, unless `additionalProperties: false` | error | error |

Two columns swapped by position go in without an error when the values fit both types: in SQLite,
`INSERT INTO person (age, name) VALUES ('swapped', 5)` stores the name `'5'` and the age `'swapped'`
*(tested)*.

### What a column can state

| | NULL | The type | Rules beyond the type | Unique, keys, references | Named types | Changing the shape |
|---|---|---|---|---|---|---|
| PostgreSQL | allowed unless `NOT NULL` | always kept | `CHECK` with any expression over the row | `UNIQUE`, `PRIMARY KEY`, `REFERENCES`, always enforced | `CREATE DOMAIN age AS integer CHECK (VALUE >= 0)`; `CREATE TYPE mood AS ENUM ('sad', 'ok')`; a composite type `CREATE TYPE … AS (name text, age integer)`, which takes no constraints | `ALTER TABLE`; a `NOT NULL` column added to a table with rows needs a default |
| SQLite | allowed unless `NOT NULL`; outside a `STRICT` table, also in a `PRIMARY KEY` that is not `INTEGER PRIMARY KEY` | **a preference**: any value is stored, and any type name accepted, unless the table is `STRICT` *(tested)* | `CHECK` *(tested)* | `UNIQUE`, `PRIMARY KEY`; `REFERENCES` enforced only after `PRAGMA foreign_keys = ON`, on each connection *(tested)* | none | `ALTER TABLE … ADD COLUMN`; a `NOT NULL` column needs a default *(tested)*; most other changes copy the table into a new one |
| MySQL | allowed unless `NOT NULL` | kept in strict mode | `CHECK`, enforced from 8.0.16, read and ignored before | `UNIQUE`, `PRIMARY KEY`, `FOREIGN KEY` | none; `ENUM('sad', 'ok')` as a column's type | `ALTER TABLE` |
| Prisma | only for a field marked `?`: `age Int?` | always kept | none in the schema | `@id`, `@unique`, `@relation` | `enum Mood { SAD OK }`; `type` blocks only on MongoDB | `prisma migrate` writes the SQL for a change |
| MongoDB | any field may be absent, unless `required` | only with a validator | `minimum`, `maxLength`, `pattern`, `enum` | unique indexes; no references | none | `collMod` changes the validator; documents already stored are not checked until they are updated |

A database checks its rules on each write, from any program. A language checks a struct's rules only
where that language's code makes or changes an instance.

## Data read in

How a program checks data parsed from JSON (or a similar format) against a declared shape.

| | Declared with | An unknown key | A missing key | `"30"` for an integer | Errors reported |
|---|---|---|---|---|---|
| JSON Schema | a JSON document: `{"type": "object", "properties": {…}, "required": ["name"]}` | allowed unless `"additionalProperties": false` | allowed unless `required`; `"default"` is a note, not filled in | error | all of them, in most validators |
| Pydantic (Python) | `class Person(BaseModel)`, fields written as in a dataclass | ignored; `extra="forbid"` refuses it, `extra="allow"` keeps it | its default; an error without one | 30; refused with `strict=True` | all of them, in one error |
| zod (TypeScript) | `z.object({ name: z.string(), age: z.number().default(0) })` | removed; `z.strictObject` refuses it, `z.looseObject` keeps it | its `.default()`; allowed if `.optional()`; otherwise an error | error; `z.coerce.number()` converts | all of them, in one error |
| Python dataclass | `Person(**json.loads(text))` | error *(tested)* | its default; an error without one | **kept as text** *(tested)* | the first one |
| PowerShell | `[Person]($text \| ConvertFrom-Json)` | error, which does not name the key *(tested)* | its default | 30 *(tested)* | the first one |
| serde (Rust) | `#[derive(Deserialize)]` | ignored; `#[serde(deny_unknown_fields)]` refuses it *(tested)* | error; `#[serde(default)]` fills it, an `Option` field is `None` *(tested)* | error *(tested)* | the first one *(tested)* |
| Go `encoding/json` | struct tags: `` Name string `json:"name"` `` | ignored; `DisallowUnknownFields()` refuses it | the zero value, without an error | error; the `,string` tag reads a quoted number | the first one; the rest is still read |
| Swift `Codable` | `struct Person: Codable` | ignored | **an error even for a field with a default**; an optional field is `nil` | error | the first one |
| Kotlin serialization | `@Serializable data class Person(…)` | **error**; `ignoreUnknownKeys = true` ignores it | its default; an error without one | — | the first one |
| C# `System.Text.Json` | the record itself | ignored | its default, or the type's (`null`, 0); an error for `required` or `[JsonRequired]` | error; `JsonNumberHandling.AllowReadingFromString` converts | the first one |

TypeScript alone checks nothing at run time: `JSON.parse` gives `any`, and a type written on it is trusted.

## Rules beyond the type

| | A range or a rule | One of a set of values | A named type with a rule | When it is checked |
|---|---|---|---|---|
| PostgreSQL | `CHECK (age >= 0)` | an `ENUM` type, or `CHECK (mood IN ('sad', 'ok'))` | `CREATE DOMAIN` | each insert and update |
| JSON Schema | `"minimum": 0`, `"maxLength": 100`, `"pattern": "…"` | `"enum": ["sad", "ok"]` | `"$defs"`, used with `"$ref"` | when the data is validated |
| Pydantic | `Field(ge=0)`, `Field(max_length=100)`, a validator function | `Literal["sad", "ok"]`, or an `Enum` | `Age = Annotated[int, Field(ge=0)]` | when made; when a field is set, only with `validate_assignment=True` |
| zod | `.min(0)`, `.max(100)`, `.regex(…)`, `.refine(fn)` | `z.enum(["sad", "ok"])` | a schema kept in a variable | at `parse` |
| PowerShell | `[ValidateRange(0, 150)]`, `[ValidatePattern("…")]` on a property | `[ValidateSet("sad", "ok")]`, or an `enum` | — | when made and when set *(tested)* |
| Raku | `where` on a `subset` | an `enum`, or a `subset` | `subset Age of Int where * >= 0`, then `has Age $.age` | when made and when set |
| Python dataclass, Rust, Go, Swift, Kotlin, C# | code in a constructor: `__post_init__`, Kotlin's `init { require(age >= 0) }` | an `enum` | a type wrapping one value, whose constructor checks it (Rust's newtype) | where the code checks |

## Notes by language

- **bash.** Associative arrays (bash 4) hold strings only and cannot nest. A function receives one by name
  (`local -n p=$1`, bash 4.3). A missing key gives empty text, and an error under `set -u` *(tested)*.
- **PowerShell.**
  - Classes from PowerShell 5.0. A method uses `$this.` for every field and needs `return`. A class in a
    module is seen only through `using module`, not `Import-Module`.
  - `[pscustomobject]@{ … }` has no type. Reading a misspelt name gives `$null` unless
    `Set-StrictMode -Version Latest`; setting one is an error *(tested)*.
- **Nushell.** `type` names a shape for a parameter. The docs' example refuses `{x: 1, y: 2}` for
  `record<x: float, y: float>` when parsed. Whether a record with an extra field, or a missing one, passes is
  not stated. `$r.c?` gives null for a missing field; `$r.c` is an error. `insert` refuses a key that is
  there; `upsert`, `update` and `merge` replace it.
- **YSH.** Reading a missing key of a Dict is an error. An `Obj` holds fields and a prototype that holds
  methods; there are no declared fields and no type checks on them.
- **Python.**
  - `dataclasses.replace(p, age=31)` gives a changed copy *(tested)*. `slots=True` refuses a misspelt
    attribute, `frozen=True` every change *(tested)*.
  - `NamedTuple` makes a tuple with names: `Point(1, 2) == (1, 2)` is True *(tested)*.
  - `TypedDict` is a plain dict at run time; only a type checker reads its fields *(tested)*.
- **Perl.** `class` is experimental from 5.38. A field is private to the methods unless `:reader` (5.40) or
  `:writer` (5.42) makes an accessor. A plain hash takes any key: reading a misspelt one gives undef, writing
  one adds it, unless `Hash::Util::lock_keys` *(tested)*. Moose and Moo add types: `has age => (is => 'ro',
  isa => 'Int', default => 0)`.
- **Raku.** `$.age` makes a read accessor, `$!age` is the field itself. The default `new` ignores a named
  argument that is not a field.
- **Ruby.** `Data` (3.2) cannot be changed. `Struct.new(:name, :age)` can, and a field left out is `nil`.
  Neither has types.
- **Lua.** A metatable gives defaults (`__index`) and can refuse new keys (`__newindex`).
- **JavaScript.** `structuredClone(p)` copies, but gives a plain object, not a `Person` *(tested)*.
  `Object.seal` refuses new properties; `Object.freeze` also refuses changes *(tested)*.
- **Rust.** `Person { age: 31, ..p }` copies the other fields from `p` *(tested)*. A newtype keeps two
  fields of one type apart: `Rect(Width(3), Height(5))`.
- **Go.** A field is seen outside its package, and by `encoding/json`, only when its name starts with a
  capital. `go vet` warns about a literal by position of a struct from another package. `encoding/json`
  matches keys ignoring case, and a missing key cannot be told from a zero value without a pointer field.
- **Swift.** The memberwise `init` is made only when the struct's body writes no `init`; one written in an
  extension keeps it.
- **C#.** A positional record makes the constructor and the properties. `required` (C# 11) makes a property
  required in `new Person { Name = "claude" }`.
- **SQLite.** Python's `sqlite3` runs a `PRAGMA foreign_keys` given inside an open transaction as a no-op
  *(tested)*.

## Where they differ

- **Three kinds.**
  - A map with any keys: bash, YSH, Lua, a JavaScript object, a Perl hash, a Nushell record, PowerShell's
    `[pscustomobject]`, MongoDB without a validator. A misspelt key is a new key.
  - A declared type checked when compiled or parsed: Rust, Go, Swift, Kotlin, C#, TypeScript, Nushell's
    typed parameters.
  - A declared type checked as the program runs: PowerShell classes, Raku, Pydantic, zod, the databases.
    Python dataclasses, Perl and Ruby check the names only, not the types.
- **Fields by position.** Two fields of one type swapped by position pass silently in every language and
  database that allows positions. The answers:
  - Names only: Perl, Raku, Pydantic, Prisma, MongoDB, a JavaScript constructor taking one object, Python
    with `kw_only=True`.
  - Names required, in the declared order: Swift. Positions only through an `init` written with `_`.
  - Names or positions, the caller picks: Python, Ruby, Kotlin, C#, SQL's `INSERT`.
  - Positions only for a tuple struct (Rust); newtypes keep same-typed fields apart.
  - Go allows positions only with every field in order; `go vet` warns across packages.
- **A field with no default** is required in Python, Ruby `Data`, Rust, Swift, Kotlin, C#, Prisma and a
  `NOT NULL` column, and in Perl with `:param` and Raku with `is required`. It takes an empty value in Go,
  PowerShell, Raku, JavaScript and Ruby `Struct`, and `NULL` in a SQL column. SQL and MongoDB allow NULL
  unless told not to; Rust, Swift, Kotlin, TypeScript and Prisma refuse it unless the type is marked
  optional.
- **A misspelt name.** When making an instance: an error almost everywhere; ignored by Raku's `new` and a
  JavaScript destructuring. When setting a field: a new field, silently, in Python (without `slots`),
  JavaScript, Lua and a Perl hash; an error in PowerShell, Pydantic and the compiled languages. In data read
  in: ignored by default in serde, Go, Swift, C#, Pydantic, JSON Schema and MongoDB, and removed by zod;
  refused by default in Kotlin serialization, a Python dataclass and a PowerShell class.
- **A wrong type.** Refused when compiled (Rust, Go, Swift, Kotlin, C#, TypeScript) or as the program runs
  (Raku, PostgreSQL, a `STRICT` SQLite table). Converted when it can be: PowerShell, Pydantic, SQL. Kept
  silently: Python dataclasses, Perl, Ruby, JavaScript, a plain SQLite table, MySQL outside strict mode
  (as 0).
- **Rules beyond the type** (a range, one of a set, unique, a reference) are written in the definition only in
  the databases, JSON Schema, Pydantic, zod, PowerShell and Raku. PostgreSQL names a type with a rule
  (`DOMAIN`), as Raku (`subset`) and Pydantic (`Annotated`) do. The compiled languages put rules in a
  constructor. Unique values and references to another record exist only in the databases.
- **Copied or shared.** Copied: Go, Swift, Nushell, C#'s `record struct`; Rust moves and copies with
  `.clone()`. Shared: every other language here. Where an instance is copied, a method that changes it is
  marked: Swift's `mutating`, Go's pointer receiver, Rust's `&mut self`, and C#'s `readonly` for the
  opposite. YSH marks the call instead (`->`). No language here that shares instances marks such a method.
- **A changed copy** in one expression: Python `replace(p, age=31)`, Ruby `p.with(age: 31)`, Kotlin
  `p.copy(age = 31)`, C# `p with { Age = 31 }`, Rust `Person { age: 31, ..p }`, Nushell
  `$p | upsert age 31`.
- **Changing the shape later** has a form only in the databases: `ALTER TABLE`, Prisma's migrations,
  MongoDB's `collMod`. A struct in a language changes with the code; data saved earlier still reads when the
  new field has a default (serde's `default`, Pydantic, Kotlin), and fails in Swift's `Codable` unless the
  field is optional.
