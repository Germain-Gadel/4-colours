// 4 Colours sample: TypeScript
// Comments should be grey.

/** Type names (interface, type alias) should be blue. */
interface User {
    id: Id;
    name: string;
    admin: boolean;
}

type Id = string | number;

enum Role {
    Reader,
    Writer,
}

const MAX_USERS = 42; // number: orange
const nothing = null; // true / false / null: orange, like numbers
const enabled = true;
const pattern = /^[a-z]+\d*$/gi; // regex
const escaped = "tab:\t newline:\n"; // escape characters: pink-red
const greeting = `Hello ${"world"}!`; // template string

class Base {}

// Classes: blue underlined; inherited class too.
class Admin extends Base {
    // Parameters: soft yellow where declared, plain where used. `this`: red.
    constructor(private readonly user: User, role: Role) {
        super();
    }

    // Function names: bold green.
    promote(level: number): boolean {
        // Operators (= + && ===) should be regular red.
        // Word operators (new, typeof, instanceof, in) stay bold red.
        const next = level + 1;
        const ok = next > 0 && typeof level === "number" && "id" in this.user;
        const copy = new Date();
        return ok && copy instanceof Date;
    }
}

// Library functions and types (console, Math, JSON): blue.
console.log(Math.max(1, 2), JSON.stringify({ a: 1 }));

// Bracket pairs: yellow, magenta, blue, green, orange, cyan.
const nested = [[{ a: [(1 + (2 * (3 - 4)))] }]];

// Uncomment the next line to see a mismatched bracket (red):
// const broken = (1 + 2));

// Deliberate type error: red squiggle, red entry in Problems (Ctrl+Shift+M).
const wrong: number = "not a number";

// Hover a symbol, press Ctrl+Space, or Alt+F12 on `promote` to see the widgets.
const admin = new Admin({ id: 1, name: "Ada", admin: true }, Role.Writer);
admin.promote(MAX_USERS);

// Find matches: press Ctrl+F and search for "user".
export { admin, nothing, enabled, pattern, escaped, greeting, nested, wrong };
