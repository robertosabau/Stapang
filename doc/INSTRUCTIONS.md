# Instructions List

This document contains all instructions supported by the Stapang interpreter.

Instructions are classified into the following groups:

- **Stack Management**
- **Input/Output**
- **Declarations**
- **Arithmetic Operations**
- **Comparison Operations**
- **Logical Operations**
- **Control Flow**

---

## Stack Management

These instructions allow the programmer to manage data on the stack.

### Push

This instruction pushes a value onto the stack. It accepts a literal value, a variable, or an array element as its parameter.

Use the `push` keyword with one of the following syntaxes:

- `push value;`
- `push name_of_variable;`
- `push name_of_array[position_of_the_array];`

### Pop

This instruction pops the value at the top of the stack and stores it in a variable or an array element.

Use the `pop` keyword with one of the following syntaxes:

- `pop name_of_variable;`
- `pop name_of_array[position_of_the_array];`

### Copy

This instruction copies the value at the top of the stack into a variable or an array element, leaving the original value on the stack.

Use the `copy` keyword with one of the following syntaxes:

- `copy name_of_variable;`
- `copy name_of_array[position_of_the_array];`

### Parse

This instruction converts the value at the top of the stack into the specified data type.

Use the `parse` keyword followed by the target data type:

- `parse data_type;`

## Input/Output

These instructions allow the programmer to interact with the user by displaying values or requesting input.

### Read

This instruction reads a value from the standard input.

Use the `read` keyword followed by the data type of the value to be read. The supported types are numeric data types and `str`.

- `read type_of_value_to_read;`

### Print

This instruction takes the value at the top of the stack and prints it to the standard output.

Use the `print` keyword without parameters:

- `print;`

### Println

This instruction takes the value at the top of the stack and prints it to the standard output, followed by a line break.

Alternatively, it can print only a line break without consuming a value from the stack by using the `newline` parameter.

Use the `println` keyword with one of the following syntaxes:

- `println;`
- `println newline;`

## Declarations

These instructions allow the programmer to declare data structures.

### Var

This instruction declares a variable with the specified identifier and data type.

Use the `var` keyword with the following syntax:

- `var name_of_variable : data_type;`

### Arr

This instruction declares an array with the specified identifier, number of positions, and data type.

Use the `arr` keyword with the following syntax:

- `arr name_of_array[number_of_positions] : data_type;`

### Function

This instruction declares a function with the specified identifier, parameters, instructions and optional return type.

If no return type is specified, the function does not return a value.

Use the `function` keyword with the following syntax:

```stapang
function function_name(list_of_parameters) [: data_type] {
    instructions
}
```

Note: This instruction is processed before the execution of the program's instructions.

### Include

This instruction allows the programmer to include code from another file.

Use the `include` keyword with the following syntax:

- `include string_with_the_file_path;`

Note: This instruction is processed before the execution of the program's instructions.

## Arithmetic Operations

These instructions allow the programmer to perform arithmetic operations following the natural operand order:

`first_value_pushed_onto_stack operation second_value_pushed_onto_stack`

Both operands must have the same data type.

### Add

This instruction adds the top two values on the stack.

- `first_value_pushed_onto_stack + second_value_pushed_onto_stack`

If both operands are strings, the instruction concatenates them. This is the only arithmetic instruction that supports a non-numeric data type.

The result is pushed onto the stack.

Use the `add` keyword without parameters:

- `add;`

### Sub

This instruction subtracts the second value from the first value on the stack.

- `first_value_pushed_onto_stack - second_value_pushed_onto_stack`

The result is pushed onto the stack.

Use the `sub` keyword without parameters:

- `sub;`

### Mult

This instruction multiplies the top two values on the stack.

- `first_value_pushed_onto_stack * second_value_pushed_onto_stack`

The result is pushed onto the stack.

Use the `mult` keyword without parameters:

- `mult;`

### Div

This instruction divides the first value on the stack by the second value.

- `first_value_pushed_onto_stack / second_value_pushed_onto_stack`

The result is pushed onto the stack.

Use the `div` keyword without parameters:

- `div;`

### Mod

This instruction calculates the remainder when dividing the first value on the stack by the second value.

- `first_value_pushed_onto_stack % second_value_pushed_onto_stack`

The result is pushed onto the stack.

Use the `mod` keyword without parameters:

- `mod;`

### Increment

This instruction takes the specified value or the top value of the stack and increments it by one.

The result replaces the original value in its respective location.

Use the `increment` keyword with one of the following syntaxes:

- `increment;`
- `increment name_of_variable;`
- `increment name_of_array[position_of_the_array];`

### Decrement

This instruction takes the specified value or the top value of the stack and decrements it by one.

The result replaces the original value in its respective location.

Use the `decrement` keyword with one of the following syntaxes:

- `decrement;`
- `decrement name_of_variable;`
- `decrement name_of_array[position_of_the_array];`

## Comparison Operations

These instructions allow the programmer to compare two values following the natural operand order:

`first_value_pushed_onto_stack operation second_value_pushed_onto_stack`

Both operands must have the same data type.

### Equal

This instruction takes the top two values from the stack and checks whether they are equal.

The result is pushed onto the stack.

Use the `equal` keyword without parameters:

- `equal;`

### Greater

This instruction takes the top two values from the stack and checks whether the first value is greater than the second.

- `first_value_pushed_onto_stack > second_value_pushed_onto_stack`

When comparing strings, lexicographical comparison based on UTF-8 bytes (case-sensitive) is used.

The result is pushed onto the stack.

Use the `greater` keyword without parameters:

- `greater;`

### Less

This instruction takes the top two values from the stack and checks whether the first value is less than the second.

- `first_value_pushed_onto_stack < second_value_pushed_onto_stack`

When comparing strings, lexicographical comparison based on UTF-8 bytes (case-sensitive) is used.

The result is pushed onto the stack.

Use the `less` keyword without parameters:

- `less;`

### Greater Equal

This instruction compares the top two values on the stack and checks whether the first value is greater than or equal to the second.

- `first_value_pushed_onto_stack >= second_value_pushed_onto_stack`

When comparing strings, lexicographical comparison based on UTF-8 bytes (case-sensitive) is used.

The result is pushed onto the stack.

Use the `greaterEqual` keyword without parameters:

- `greaterEqual;`

### Less Equal

This instruction compares the top two values on the stack and checks whether the first value is less than or equal to the second.

- `first_value_pushed_onto_stack <= second_value_pushed_onto_stack`

When comparing strings, lexicographical comparison based on UTF-8 bytes (case-sensitive) is used.

The result is pushed onto the stack.

Use the `lessEqual` keyword without parameters:

- `lessEqual;`

## Logical Operations

These instructions allow the programmer to perform logical operations.

Both operands must be Boolean values.

### And

This instruction takes the top two values from the stack and checks whether both are `true`.

The result is pushed onto the stack.

Use the `and` keyword without parameters:

- `and;`

### Or

This instruction takes the top two values from the stack and checks whether at least one of the values is `true`.

The result is pushed onto the stack.

Use the `or` keyword without parameters:

- `or;`

### Not

This instruction takes the value at the top of the stack and returns its logical negation.

The result is pushed onto the stack.

Use the `not` keyword without parameters:

- `not;`

## Control Flow

These instructions allow the programmer to control the execution flow of the program.

### If

This instruction evaluates the Boolean value at the top of the stack. If the value is `true`, the instructions inside the `if` block are executed. Otherwise, an optional `else` block can be executed.

Use the `if` keyword followed by a code block enclosed in `{}`. The optional alternative branch uses the `else` keyword, also followed by a code block.

```stapang
if {
    instructions
}
# Optional
else {
    instructions
}
```

### While

This instruction evaluates the Boolean value at the top of the stack. If it is `true`, the instructions inside the `while` block are executed. Once the block finishes executing, the interpreter evaluates the Boolean value at the top of the stack again. This process continues as long as the condition evaluates to `true`.

Use the `while` keyword followed by a code block enclosed in `{}`:

```stapang
while {
    instructions
}
```

### Do

This instruction allows the programmer to call a function.

Use the `do` keyword followed by the name of the function to be called and its arguments:

- `do function_name(list_of_arguments);`

### Return

This instruction terminates the execution of the current function and optionally specifies the value to be returned.

If a value is provided, the function returns that value. Otherwise, it does not return a value.

Use the `return` keyword with one of the following syntaxes:

- `return;`
- `return value;`
- `return name_of_variable;`
- `return name_of_array[position_of_the_array];`