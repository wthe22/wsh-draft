# wdocs 0.1


# https://docutils.sourceforge.io/docs/ref/rst/restructuredtext.html


@ /metadata
compat_flags:
compat_ro_flags:
incompat_flags:


@ /content

# Commands
clear
echo [-n] [-c] [strings]
set <opt> var op value
    opt: --int --str --float --datetime --date --time
        --bool --mapping --list --optional
    op: = += -= *= /= %= ^=
unset var
sleep ms
read
pause?
call?
exit
pass?
random
true
false

# Language Design

if (<condition>) {

} else {

}

if (a op b)
    op: == != < > <= >= () ! && || path
if (${text} == "") ...
if (${num} < 0) ...
if (${date1} < date2) ...
if (${file} path <opt>) ...
    -a exists
    -b block device
    -c character device
    -d directory
    -e exists
    -f regular file
    -g setgid bit set
    -G match group id
    -h symbolic link
    -k sticky bit set
    -L symbolic link
    -N access time not newer than modification time
    -O owner id set
    -p named pipe
    -r readable
    -s non-zero size
    -S socket
    -t fd is open and associated with a terminal
    -u setuid bit set
    -w writable
    -x executable
    -nt A newer than B
    -of A older than B
    -ef equal file

case <value> {
    <value>: <command>
}

loop {
    continue
    break
}

for <var> in [<list / iter>] {

}

fn <function_name> {
    ${args.0}
    return <n>
}


# Data type
value -> string / list / mapping / int / float / bool / none

# Expansion
$ -> single argument
${var} -> variable
$(cmd) -> command, allow: all
$(cmd)? -> command exit code, allow: all
$[calc] -> calculations, allow: var

# Expansion as multiple arguments
$..{var} -> expand variable as multiple arguments
$..(cmd) -> expand command output as multiple arguments

# Variable
${var.subkey} -> variable, subkey, index

# Variable: const
PID
SCRIPT
FN

# Variable: env
PATH
OS
HOSTNAME

# Variable: generated
TIME
DATE
DATETIME
TMP
USERNAME



# Variable: string
${var:~1} -> exclude 1st
${var:~1,-1} -> exclude 1st and last
${var:~{s},{n}} -> start at s, get n


# Variable: list & mapping
${var:len} -> length of string, list, mapping
${var:keys} -> keys of mapping

# Variable: path
${var:-nx} -> variable, path components
${var:-dpnx} -> variable, path components

# String with variable expansion
"{normal}" -> normal string
$"{var}" -> string, allow: var, no: calc cmd

# Calculations
$[{a} + 1 - 2 * 3 / (4 - 3)] -> calculations, allow: var
$[2 ^ 10] -> calculations
 math: + - * / % **
 bitwise: << >> & ^ | ~
