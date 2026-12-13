# Bug List

This document contains all bugs that have been found in the Stapang interpreter across all versions.

Bugs are classified according to their status:

- **Solved:** Bugs that have been fixed.
- **Unsolved:** Bugs that have not yet been fixed and are still present in the interpreter.

Each bug is assigned a unique hexadecimal identifier.

For solved bugs, the version in which they were fixed is also specified.

## Bug 0x0001 — Multiple Definitions with the Same Structure

**Status:** Solved in 0.2.0-exp.1

### Description

After declaring a variable, it is possible to declare another variable with the same name but a different type. The same issue occurs with arrays.

Examples:

```stapang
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

```stapang
var x: int;
arr x[40]: bool; # This should not be allowed.
```

## Bug 0x0003 — False Syntax Error When Exiting an If Statement

**Status:** Solved in 0.2.0-exp.1

### Description

After an `if` statement, a syntax error is raised indicating that a keyword was expected, even though the next instruction is valid.

Example:

```stapang
push true;
if {
    push "Hello";
    print;
}
push 5; # This line incorrectly causes a "keyword expected" error.
```

## Bug 0x0004 — Unsigned Integer Underflow During Subtraction

**Status:** Solved in 0.2.0-exp.1

### Description

All positive integer literals are interpreted as unsigned integers (`uint`). Consequently, subtracting a larger positive integer from a smaller one causes an underflow instead of producing the expected negative result.

Example:

```stapang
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

```stapang
arr x[9999999999]: int;
# This declaration is accepted by the interpreter,
# but the requested allocation cannot be completed.
```

## Bug 0x0006 — Unchecked Numeric Limits

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter allows values to pass the pre-runtime checks even when they exceed the limits of their respective numeric types.

Example:

```stapang
push 9223372036854775808; # This number exceeds the 64-bit signed integer limit and should not be accepted.
print;
```

## Bug 0x0007 — False Syntax Error with the mod Instruction

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter does not recognize the `mod` instruction as a valid keyword.

Example:

```stapang
push 1;
push 2;
mod; # The instruction is not recognized as a keyword.
```

## Bug 0x0008 — Undetected Arithmetic Overflow

**Status:** Solved in 0.2.0-exp.1

### Description

The interpreter does not detect arithmetic overflow when it occurs.

Example:

```stapang
push 1;
push 9223372036854775807;
add; # This should raise an error.
```

## Bug 0x0009 — Any-Type Variables Do Not Work

**Status:** Solved in 0.2.0-exp.1

### Description

Variables of type `any` do not accept values of any type.

Example:

```stapang
var value: any;

push 25; # This raises an error when it should not.
```