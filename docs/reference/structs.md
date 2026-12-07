# Structs and schemas across languages and databases

How languages define a type with named fields (a struct, record or class) and how databases define a
table's columns: the syntax and the features. Inheritance and generic types are not covered.

Marked *(tested)*: run on Windows with Windows PowerShell 5.1, Python 3.15, Perl 5.42, Node 26, Rust 1.98
with serde_json, bash 5.3, and SQLite 3.53 through Python. The rest is from each language's documentation.

## Syntax

Each defines a person with a name and an age, and makes one.

```
PowerShell  class Person { [string]$Name = ""; [int]$Age = 0 }
            [Person]@{ Name = "claude"; Age = 30 }

Nushell     type Person = record<name: string, age: int>
            {name: "claude", age: 30}

YSH         {name: 'claude', age: 30}

Python      @dataclass
            class Person:
                name: str = ""
                age: int = 0
            Person(name="claude", age=30)

Perl        class Person { field $name :param = ""; field $age :param = 0; }
            Person->new(name => "claude", age => 30)

Raku        class Person { has Str $.name = ""; has Int $.age = 0; }
            Person.new(name => "claude", age => 30)

Ruby        Person = Data.define(:name, :age)
            Person.new(name: "claude", age: 30)

Lua         {name = "claude", age = 30}

JavaScript  class Person { constructor({ name = "", age = 0 } = {}) { this.name = name; this.age = age } }
            new Person({ name: "claude", age: 30 })

TypeScript  interface Person { name: string; age?: number }
            const p: Person = { name: "claude", age: 30 }

Rust        struct Person { name: String, age: u32 }
            Person { name: "claude".into(), age: 30 }

Go          type Person struct { Name string; Age int }
            Person{Name: "claude", Age: 30}

Swift       struct Person { var name: String = ""; var age: Int = 0 }
            Person(name: "claude", age: 30)

Kotlin      data class Person(val name: String = "", val age: Int = 0)
            Person(name = "claude", age = 30)

C#          record Person(string Name = "", int Age = 0);
            new Person(Name: "claude", Age: 30)

SQL         CREATE TABLE person (name text NOT NULL DEFAULT '', age integer DEFAULT 0 CHECK (age >= 0));
            INSERT INTO person (name, age) VALUES ('claude', 30);

Prisma      model Person {
              id   Int    @id @default(autoincrement())
              name String @default("")
              age  Int    @default(0)
            }

MongoDB     db.createCollection("person", { validator: { $jsonSchema: {
                required: ["name"],
                properties: { name: { bsonType: "string" }, age: { bsonType: "number", minimum: 0 } }
            } } })
            db.person.insertOne({ name: "claude", age: 30 })
```

YSH, Lua and bash (`declare -A p=([name]=claude [age]=30)`) have no declared fields: the value is a map.
Batch has no form. SQL is the same in PostgreSQL, SQLite and MySQL; SQLite checks the types only in a table
ending in `STRICT`. Perl needs `use experimental 'class';`.

## Fields

| | Types checked | A default | A field with no default | An optional field | A read-only field | Rules beyond the type |
|---|---|---|---|---|---|---|
| PowerShell | as it runs; `"30"` becomes 30 | `= 0` | the type's empty value | any field can be `$null` | no form | `[ValidateRange(0, 150)]` *(tested)*, `[ValidateSet(…)]` |
| Nushell | when parsed | no form | — | `$r.age?` reads a missing field as null | every value | no form |
| YSH | no types | no form | — | — | no form | no form |
| Python | **no** *(tested)* | `= 0` | required | `age: int \| None = None` | `frozen=True`, for every field | no form |
| Perl | no types | `= 0` | required with `:param` | any field can be undef | every field, unless `:writer` | no form |
| Raku | as it runs | `= 0` | undefined; `is required` makes it required | any field can be undefined | every field, unless `is rw` | `subset Age of Int where * >= 0` |
| Ruby | no types | through `initialize` | required | any field can be nil | every field | no form |
| Lua | no types | no form | — | any key | no form | no form |
| JavaScript | no types | `= 0` | `undefined` | any property | `Object.freeze`, for every field | no form |
| TypeScript | when compiled | no form | required | `age?: number` | `readonly` | no form |
| Rust | when compiled | no form; `#[derive(Default)]` | required | `Option<u32>` | every field, unless bound with `let mut` | no form |
| Go | when compiled | no form | the zero value | a pointer: `*int` | no form | no form |
| Swift | when compiled | `= 0` | required | `Int?` | `let` | no form |
| Kotlin | when compiled | `= 0` | required | `Int?` | `val` | no form |
| C# | when compiled | `= 0` | required | `int?` | every field | no form |
| PostgreSQL | always | `DEFAULT 0` | `NULL` | every column, unless `NOT NULL` | no form | `CHECK`, `UNIQUE`, `REFERENCES`, `CREATE DOMAIN` |
| SQLite | only in a `STRICT` table *(tested)* | `DEFAULT 0` | `NULL` | every column, unless `NOT NULL` | no form | `CHECK`, `UNIQUE`, `REFERENCES` *(tested)* |
| MySQL | in strict mode (the default) | `DEFAULT 0` | `NULL` | every column, unless `NOT NULL` | no form | `CHECK`, `UNIQUE`, `FOREIGN KEY` |
| Prisma | always | `@default(0)` | required | `Int?` | no form | `@unique`, `@relation` |
| MongoDB | with a validator | no form | absent | every field, unless `required` | no form | `minimum`, `pattern`, `enum` |

## Instances

| | By name | By position | `b = a` | Equal when the fields are | A changed copy | A method that changes its instance |
|---|---|---|---|---|---|---|
| PowerShell | yes | through a constructor written by hand | shared *(tested)* | no *(tested)* | no form | not marked |
| Nushell | a record literal | — | copied | yes | `$p \| upsert age 31` | — |
| YSH | — | — | shared | not stated | no form | called with `->` instead of `.` |
| Python | yes | yes; refused with `kw_only=True` *(tested)* | shared *(tested)* | yes *(tested)* | `replace(p, age=31)` *(tested)* | not marked |
| Perl | yes | no form *(tested)* | shared *(tested)* | no *(tested)* | no form | not marked |
| Raku | yes | no form | shared | with `eqv` | `$p.clone(age => 31)` | not marked |
| Ruby | yes | yes | shared | yes | `p.with(age: 31)` | none can change it |
| Lua | — | — | shared | no | no form | not marked |
| JavaScript | as the constructor is written | as the constructor is written | shared *(tested)* | no *(tested)* | `{ ...p, age: 31 }`, a plain object | not marked |
| TypeScript | an object literal | — | shared | no | `{ ...p, age: 31 }` | not marked |
| Rust | yes | only a tuple struct: `Rect(3, 5)` | moved; `.clone()` copies | with `#[derive(PartialEq)]` *(tested)* | `Person { age: 31, ..p }` *(tested)* | `&mut self` |
| Go | yes | yes, every field in order | copied | `==` | copy, then set | a pointer receiver: `(p *Person)` |
| Swift | yes, in the declared order | through an `init` written by hand | copied | with `Equatable` | copy, then set | `mutating func` |
| Kotlin | yes, any order | yes | shared | yes | `p.copy(age = 31)` | not marked |
| C# | yes, any order | yes | shared; a `record struct` is copied | yes | `p with { Age = 31 }` | in a struct, `readonly` marks the methods that do not |

Databases: SQL takes a row's values by name (`INSERT INTO person (name, age) VALUES …`) or by position
(`INSERT INTO person VALUES …`); Prisma and MongoDB by name only.

## Beyond syntax and features

Behaviour, data read in, and notes. Not needed to compare the syntax and the features.

### When a name or a type is wrong

| | A misspelt name when made | A misspelt name when set | A wrong type |
|---|---|---|---|
| PowerShell | error *(tested)* | error *(tested)* | `"30"` becomes 30; `"thirty"` is an error *(tested)* |
| Python | error *(tested)* | **a new attribute**; an error with `slots=True` *(tested)* | **kept** *(tested)* |
| Perl | error *(tested)* | — | kept *(tested)* |
| Raku | **ignored** | error | error |
| Ruby | error | — | kept |
| Lua | a new key | a new key | kept |
| JavaScript | **ignored** by the destructuring *(tested)* | **a new property**; an error after `Object.seal` *(tested)* | kept *(tested)* |
| TypeScript | error in an object literal; passes through a variable | error | error when compiled |
| Rust, Go, Swift, Kotlin, C# | error when compiled *(tested in Rust)* | error when compiled | error when compiled |
| PostgreSQL | error | error | `'30'` becomes 30; `'thirty'` is an error |
| SQLite | error *(tested)* | error *(tested)* | `'30'` becomes 30; **`'thirty'` is kept as text** outside a `STRICT` table *(tested)* |
| MySQL | error | error | an error in strict mode; **0 with a warning** otherwise |
| MongoDB | **a new field**, unless `additionalProperties: false` | the same | error |

Two fields of one type swapped by position pass silently everywhere positions are allowed. In SQLite,
`INSERT INTO person (age, name) VALUES ('swapped', 5)` stores the age as the text `'swapped'` *(tested)*.

### Data read in

| | Declared with | An unknown key | A missing key | `"30"` for an integer |
|---|---|---|---|---|
| JSON Schema | a JSON document | allowed unless `"additionalProperties": false` | allowed unless `required`; `"default"` is not filled in | error |
| Pydantic (Python) | `class Person(BaseModel)` | ignored; `extra="forbid"` refuses it | its default; an error without one | 30; refused with `strict=True` |
| zod (TypeScript) | `z.object({ … })` | removed; `z.strictObject` refuses it | its `.default()`; an error without one | error; `z.coerce.number()` converts |
| Python dataclass | `Person(**json.loads(text))` | error *(tested)* | its default; an error without one | **kept as text** *(tested)* |
| PowerShell | `[Person]($text \| ConvertFrom-Json)` | error, which does not name the key *(tested)* | its default | 30 *(tested)* |
| serde (Rust) | `#[derive(Deserialize)]` | ignored; `deny_unknown_fields` refuses it *(tested)* | error; `#[serde(default)]` fills it *(tested)* | error *(tested)* |
| Go `encoding/json` | struct tags | ignored; `DisallowUnknownFields()` refuses it | the zero value, without an error | error |
| Swift `Codable` | `struct Person: Codable` | ignored | **an error even for a field with a default** | error |
| Kotlin serialization | `@Serializable` | **error**; `ignoreUnknownKeys = true` ignores it | its default; an error without one | — |
| C# `System.Text.Json` | the record itself | ignored | its default, or the type's; an error for `required` | error |

Pydantic and zod report every error at once; the others stop at the first. TypeScript checks nothing at run
time: `JSON.parse` gives `any`.

### Notes

- **PowerShell.** A hashtable cast needs a constructor with no arguments *(tested)*. Names ignore case
  *(tested)*. A method uses `$this.` for every field and needs `return`. `[pscustomobject]@{ … }` has no
  type; reading a misspelt name gives `$null` unless `Set-StrictMode -Version Latest` *(tested)*.
- **Nushell.** Whether a record with an extra or a missing field passes a `record<…>` type is not stated.
- **YSH.** Reading a missing key is an error. Methods are `func`s in an `Obj`'s prototype.
- **Python.** A field with no default must come before every field with one, unless `kw_only=True`. A list
  or dict default needs `field(default_factory=list)` *(tested)*.
- **Perl.** `class` is experimental from 5.38; `:reader` from 5.40, `:writer` from 5.42. A plain hash takes
  any key unless `Hash::Util::lock_keys` *(tested)*.
- **Ruby.** A default is written as `def initialize(name: "", age: 0) = super` in `Data.define`'s block.
  `Struct.new(:name, :age)` can be changed, and a field left out is `nil`.
- **Rust.** A newtype keeps two fields of one type apart: `Rect(Width(3), Height(5))`.
- **Go.** Only a field whose name starts with a capital is seen outside its package and by `encoding/json`,
  which matches keys ignoring case. `go vet` warns about a literal by position of another package's struct.
- **Swift.** Positions need an `init` whose labels are `_`. Writing any `init` in the struct's body removes
  the made one; an `init` written in an extension keeps it.
- **Databases.** A database checks its rules on every write, from any program; a language checks only in its
  own code. Only databases have a form to change the shape later: `ALTER TABLE`, Prisma's migrations,
  MongoDB's `collMod`. A `NOT NULL` column added to a table with rows needs a default *(tested)*. SQLite
  checks `REFERENCES` only after `PRAGMA foreign_keys = ON` on each connection *(tested)*; MySQL checks
  `CHECK` from 8.0.16.
