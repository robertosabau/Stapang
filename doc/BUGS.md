# Bug List

## Bug 0x0001 — Multiple Definitions with the Same Structure

**Status:** Solved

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

**Status:** Solved

### Description

After declaring a variable with a given name, it is possible to reuse that name to declare an array, and vice versa.

Example:

```
var x: int;
arr x[40]: bool; # This should not be allowed.
```

## Bug 0x0003 — False Syntax Error When Exiting an If Statement

**Status:** Solved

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

**Status:** Solved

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

**Status:** Unresolved

### Description

The interpreter allows declaring arrays with a number of elements that cannot be allocated by its implementation.

Example:

```
arr x[9999999999]: int;
# This declaration is accepted by the interpreter,
# but the requested allocation cannot be completed.
```

## Bug 0x0006 — Unchecked numeric limits

**Status:** Solved

### Description

The interpreter allows pass the pre-runtine checks with values that are not correct for the numeric types.

Example:

```
push 9223372036854775808; # This number is over limit of 64 bits and should not be accepted
print;
```

## Bug 0x0007 — False Syntax Error with mod instruction

**Status:** Solved

### Description

The interpreter do not detects mod instruction as a keyword

Example:

```
push 1;
push 2;
mod; # Not detected as keyword
```
## Bug 0x0008 — Overflow not detected

**Status:** Unresolved

### Description

The interpreter do not detects overflow when it happens

Example:

```
push 1;
push 9223372036854775807;
add; # Should launch an error
```