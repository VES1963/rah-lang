Welcome to my very own little language!!!

This is the most simple language I could think of how to create and even though it is that simple I am incredibly proud of it as it
Is the first successful compiler I have created!

The syntax is like this:

  variable declarations: \
  **let** *name* = `expression`$\text{;}^{?}$

  exit statement (hardcoded): \
  **exit** `expression`$\text{;}^{?}$

  code blocks/scopes: \
  **{** `code` eg. **let** *a* = `100` **}** \
  Anything declared within the scope will be unavailable outside of it as well as being basically deleted, but you can access external
  variables from inside of it.

conditional statements: \
  if statements: \
  **{** `code to be executed if true` **}** **if** `expression`$\text{;}^{?}$
  
  while statements: \
  **{** `code to be executed while true` **}** **while** `expression`$\text{;}^{?}$

All expressions that do not evaluate to 0 are true

function declarations: \
local: \
  **{** `code to be executed` **}** **fn** *name* $\text{[arg1, arg2, .. argN]}^\text{?}\text{;}^{?}$ \
global/public: \
  **{** `code to be executed` **}** **fn** *name* (**extern** before/after) $\text{[arg1, arg2, .. argN]}^\text{?}\text{;}^{?}$ \
externally declared: \
  **fn** *name* **extern** $\text{[arg1, arg2, .. argN]}^\text{?}\text{;}^{?}$ \

operations: \
  *lhs* = *rhs* == what was assigned \
  *lhs* + *rhs* == sum \
  *lhs* += *rhs* == sum which was assigned \
  *lhs* - *rhs* == difference \
  *lhs* -= *rhs* == difference which was assigned \
  *lhs* * *rhs* == product \
  *lhs* *= *rhs* == product which was assigned \
  *lhs* / *rhs* == quotient \
  *lhs* /= *rhs* == quotient which was assigned \
  *lhs* % *rhs* == remainder \
  *lhs* == *rhs* == 0xFFFFFFFFFFFFFFFF if equal or 0 if not equal \
  *lhs* != *rhs* == 0xFFFFFFFFFFFFFFFF if not equal or 0 if equal \
  \* *expr* == dereference (dereferences an address) \
  & *identifier* == address of (address of a variable) \
  ! *expr* == bitwise inversion (not) \
  ( *expr* ) == what *expr* evaluates to ( "( .. )" always returns whatever the internal
                expression would result in if no other operations were performed around it )


Compiler flags: \
  -o = output flag and expects finished program filepath behind it \
  -d = debug flag which outputs all intermediate representations of
       the code as well as outputting the finished assembly next to the program \
  -no_main = in case you don't want the file itself to be considered the **main** function \
  -- = all other arguments after are passed directly to gcc which is used to assemble and link the finished program \





