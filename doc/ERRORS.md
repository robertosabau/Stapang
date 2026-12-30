# Error List

This document contains all errors that can be raised by the Stapang interpreter.

Errors are classified into two categories:

- **Syntax Error:** Errors detected during syntax analysis.
- **Runtime Error:** Errors detected during program execution.

Each error has a unique hexadecimal identifier.

---

## 0x0001 — Unclosed String

**Type:** Syntax Error

### Description

This error occurs when a string literal is found without a closing double quotation mark (`"`).

Example:

```stapang
push "Hello; # This triggers the error.
```

## 0x0002 — Invalid Character

**Type:** Syntax Error

### Description

This error occurs when a character that is not allowed by the language syntax is detected. The error message identifies the invalid character.

Example:

```stapang
push $; # The character $ triggers the error.
```

## 0x0003 — Invalid Identifier

**Type:** Syntax Error

### Description

This error occurs when an identifier used for a variable or an array contains an invalid character. The error message identifies the invalid identifier.

Example:

```stapang
var x$:int; # The character $ triggers the error.
```

## 0x0004 — Keyword Expected

**Type:** Syntax Error

### Description

This error occurs when the interpreter expects an instruction to begin with a keyword but does not find a valid one.

Example:

```stapang
x:int; # This triggers the error.
```

## 0x0005 — Value Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction requires a value but none is provided. This includes explicit values and references to variables or arrays.

Example:

```stapang
push; # This triggers the error.
```

## 0x0006 — Semicolon Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction is not terminated with a semicolon (`;`).

Example:

```stapang
print # This triggers the error.
```

## 0x0007 — Opening Bracket Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction, such as `arr`, expects an opening bracket (`[`) but does not find one.

Example:

```stapang
arr x:int; # This triggers the error.
```

## 0x0008 — Closing Bracket Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects a closing bracket (`]`) but does not find one.

Example:

```stapang
arr x[3:int; # This triggers the error.
```

## 0x0009 — Number Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects a numeric value but does not find one.

Example:

```stapang
arr x[]:int; # This triggers the error.
```

## 0x000A — Opening Brace Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects an opening brace (`{`) but does not find one.

Example:

```stapang
while
    push "Hello";
    print;
}
# This triggers the error.
```

## 0x000B — Closing Brace Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects a closing brace (`}`) but does not find one.

Example:

```stapang
while {
    push "Hello";
    print;
# This triggers the error.
```

## 0x000C — Colon Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects a colon (`:`) but does not find one.

Example:

```stapang
var x; # This triggers the error.
```

## 0x000D — Type Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects a data type but does not find one.

Example:

```stapang
read; # This triggers the error.
```

## 0x000E — Boolean Expected

**Type:** Runtime Error

### Description

This error occurs when an `if` or `while` instruction expects a Boolean value at the top of the stack but finds a value of another type.

Example:

```stapang
push 5;
if { # This triggers the error.
    print;
}
```

## 0x000F — Stack Empty

**Type:** Runtime Error

### Description

This error occurs when an instruction attempts to retrieve one or more values from the stack, but the stack does not contain enough values. The error message indicates how many values the instruction expected to retrieve and how many were actually available.

Example:

```stapang
var x:int;
pop x; # This triggers the error.
```

## 0x0010 — Variable Not Defined

**Type:** Runtime Error

### Description

This error occurs when an instruction attempts to access a variable that has not been defined.

Example:

```stapang
push x; # Variable x has not been defined.
```

## 0x0011 — Array Not Defined

**Type:** Runtime Error

### Description

This error occurs when an instruction attempts to access an array that has not been defined.

Example:

```stapang
push x[2]; # Array x has not been defined.
```

## 0x0012 — Internal

**Type:** Runtime Error

### Description

This error occurs when the interpreter reaches a part of the code that should never be executed.

If you encounter this error, please report it and describe the steps that caused it.

## 0x0013 — Out of Bounds

**Type:** Runtime Error

### Description

This error occurs when an attempt is made to access an array position outside its valid index range.

Example:

```stapang
arr x[2]:int;
push x[3]; # This triggers the error.
```

## 0x0014 — Invalid Type

**Type:** Runtime Error

### Description

This error occurs when an operation is performed using a value whose type does not support that operation or is incompatible with the type of another operand.

Example:

```stapang
push true;
push true;
add; # This triggers the error.
```

## 0x0015 — Division by Zero

**Type:** Runtime Error

### Description

This error occurs when a division or modulo operation attempts to divide by zero.

Example:

```stapang
push 3;
push 0;
div; # This triggers the error.
```

## 0x0016 — Read

**Type:** Runtime Error

### Description

This error occurs when the standard input stream (`stdin`) is closed, unavailable, or cannot provide input.

## 0x0017 — Conversion Error

**Type:** Runtime Error

### Description

This error occurs when an attempt to convert a value from one type to another fails. This can happen when the `read` instruction receives input that cannot be converted to the requested type.

Example:

```stapang
read int; # This triggers the error if the input is not a valid integer.
```

## 0x0018 — Invalid Value

**Type:** Runtime Error

### Description

This error occurs when an attempt is made to assign a value to a variable or an array position that is incompatible with its declared type.

Example:

```stapang
var x:int;
push "Hello";
pop x; # This triggers the error.
```

## 0x0019 — Variable Not Initialized

**Type:** Runtime Error

### Description

This error occurs when an attempt is made to retrieve the value of a variable that has been defined but not initialized.

Example:

```stapang
var x:int;
push x; # This triggers the error.
```

## 0x001A — Array Not Initialized

**Type:** Runtime Error

### Description

This error occurs when an attempt is made to retrieve the value of an array position that has not been initialized.

Example:

```stapang
arr x[2]:int;
push x[1]; # This triggers the error.
```

## 0x001B — Symbol Redefined

**Type:** Runtime Error

### Description

This error occurs when an attempt is made to redefine a symbol that has already been defined.

Example:

```stapang
var x:int;
var x:uint; # This triggers the error.
```

## 0x001C — Invalid Number

**Type:** Syntax Error

### Description

This error occurs when the interpreter encounters an invalid numeric literal. The error message identifies the invalid number.

Example:

```stapang
push 12fbd; # This triggers the error.
```

## 0x001D — Identifier Expected

**Type:** Syntax Error

### Description

This error occurs when an instruction expects an identifier but does not find one.

Example:

```stapang
var : int; # This triggers the error.
```

## 0x001E — Memory Allocation Failed

**Type:** Runtime Error

### Description

This error occurs when an instruction requests a memory allocation that cannot be completed.

Example:

```stapang
arr x[9999999999]:int; # This triggers the error.
```

## 0x001F — Arithmetic Overflow

**Type:** Runtime Error

### Description

This error occurs when an arithmetic operation produces a result that exceeds the representable range of its numeric type.

Example:

```stapang
push 1;
push 9223372036854775807;
add; # This triggers the error.
```
## 0x0020 — Open Parenthesis Expected

**Type:** Syntax Error

### Description

This error occurs when an instructions expects an open parenthesis and does not found one.
Example:

```stapang
function addition { # This triggers the error.
    push "hello";
    print;
}
```
## 0x0021 — Close Parenthesis Expected

**Type:** Syntax Error

### Description

This error occurs when an instructions expects a close parenthesis and does not found one.
Example:

```stapang
function addition ( { # This triggers the error.
    push "hello";
    print;
}
```
## 0x0022 — Comma Expected

**Type:** Syntax Error

### Description

This error occurs when an instructions expects a comma and does not found one.
Example:

```stapang
function addition (var num2:int var num1:int) { # This triggers the error.
    push "hello";
    print;
}
```

## 0x0023 — Data Structure Expected

**Type:** Syntax Error

### Description

This error occurs when an instructions expects a data structure type and does not found one.
Example:

```stapang
function addition ( num2:int, var num1:int) { # This triggers the error.
    push "hello";
    print;
}
```

## 0x0024 — Symbol not defined

**Type:** Runtime Error

### Description

This error occurs when a symbol is used but no defined.
Example:

```stapang
do addition(); # This triggers the error.
```

## 0x0025 — Invalid Argument

**Type:** Runtime Error

### Description

This error occurs when a the programmer calls a function with an invalid argument.
Example:

```stapang

function addition(var x:int){
    push "Hello";
    print;
}

arr z[3]:int;

do addition(z); # This triggers the error.
```
## 0x0026 — Invalid Return Value

**Type:** Runtime Error

### Description

This error occurs when a the programmer calls a function and returns an invalid value.
Example:

```stapang

function addition(var x:int){
    push "Hello";
    print;
    return 3; # This triggers the error.
}

arr x:int; push 3; pop x;

do addition(z); 
```
## 0x0027 — String Expected

**Type:** Syntax Error

### Description

This error occurs when an instructions expects a string and does not found it.
Example:

```stapang
include ; #This triggers the error

```
## 0x0028 — Array Initializer of Lenght X Expected

**Type:** Runtime Error

### Description

This error occurs when you declare an array of X positions but you inicializated as an array of a diferent lenght array
Example:

```stapang
arr x[4]:int={2}; #This triggers the error

```
## 0x0029 — Function Expected

**Type:** Runtime Error

### Description

This error occurs when you put a not function in the do instruction
Example:

```stapang
var x:int=3;
do x(); #This triggers the error

```
## 0x0030 — Modify constant

**Type:** Runtime Error

### Description

This error occurs when try to modify the value of a constant variable or array
Example:

```stapang
var const x:int=3;
push 4;
pop x; #This triggers the error

```
## 0x0031 — Constant not initialized

**Type:** Syntax Error

### Description

This error occurs when a constant symbol is not initialized
Example:

```stapang
var const x:int; #This triggers the error

```
## 0x0032 — Max Recursion Depth Exceeded

**Type:** Runtime Error

### Description

This error occurs when a programm exceeds the recursion depth limit
Example:

```stapang
function fun(){
    do fun(); #This triggers the error
}
do fun();

```