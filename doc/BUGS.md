# Bug List

This document contains all bugs that have been found in the Stapang interpreter across all versions.

Bugs are classified according to their status:

- **Solved:** Bugs that have been fixed.
- **Unsolved:** Bugs that have not yet been fixed and are still present in the interpreter.

Each bug is assigned a unique hexadecimal identifier.

For solved bugs, the version in which they were fixed is also specified

## Bug 0x0001 — Multiple Definitions with the Same Structure

**Status:** Solved in 0.2.0-exp.1

### Description

After declaring a variable, it is possible to declare another variable with the same name but a different type. The same issue occurs with arrays.

Examples:

```
var x: int;
var x: uint; # This should not be allowed.

arr y[4]: int;
arr y[2]: str; # This should not be allowed.
```

## Bug 0x0002 — Multiple Definitions with Different Structures

**Status:** Solved in 0.2.0-exp.1

### Description

After declaring a variable with a given name, it is possible to reuse that name to declare an array, and vice versa.

Example:

```
var x: int;
arr x[40]: bool; # This should not be allowed.
```

## Bug 0x0003 — False Syntax Error When Exiting an If Statement

**Status:** Solved in 0.2.0-exp.1

### Description

After an `if` statement, a syntax error is raised indicating that a keyword was expected, even though the next instruction is valid.

Example:

```
push true;
if {
    push "Hello";
    print;
}
push 5; # This line incorrectly causes a keyword expected error.
```

## Bug 0x0004 — Unsigned Integer Underflow During Subtraction

**Status:** Solved in 0.2.0-exp.1

### Description

All positive integer literals are interpreted as unsigned integers (`uint`). Consequently, subtracting a larger positive integer from a smaller one causes an underflow instead of producing the expected negative result.

Example:

```
push 3;
push 1;
sub;
print; # This prints 18446744073709551614 instead of -2.
```

## Bug 0x0005 — Array Size Exceeds Available Allocation Limits

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter allows declaring arrays with a number of elements that cannot be allocated by its implementation.

Example:

```
arr x[9999999999]: int;
# This declaration is accepted by the interpreter,
# but the requested allocation cannot be completed.
```

## Bug 0x0006 — Unchecked numeric limits

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter allows values to pass the pre-runtime checks even when they exceed the limits of their respective numeric types.

Example:

```
push 9223372036854775808; # This number is over limit of 64 bits and should not be accepted
print;
```

## Bug 0x0007 — False Syntax Error with mod instruction

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter does not recognize the mod instruction as a valid keyword.

Example:

```
push 1;
push 2;
mod; # Not detected as keyword
```
## Bug 0x0008 — Overflow not detected

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter does not detect arithmetic overflow when it occurs.

Example:

```
push 1;
push 9223372036854775807;
add; # Should launch an error
```

## Bug 0x0009 — Any variable do not work

**Status:** Solved in 0.2.0-exp.1

### Description

The variable with type `any` do not accept any value

Example:

```
var value:any;

push 25; # Launches an error when it should not.
```
