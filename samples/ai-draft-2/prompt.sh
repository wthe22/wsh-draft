# One-liners typed at the prompt. The prompt runs the same language as a script, with one difference:
# a value alone on a line is printed, where a script calls it an error ("value not used").

git status
git log --oneline | findstr fix              # programs piped: text flows between them
echo $(python --version)                     # Python 3.14.0
$(python --version).split()                  # [Python, 3.14.0]: a value alone is printed
$[2 ** 10]                                   # 1024: computing always has its $[ ]
echo $[2 ** 10] KiB                          # 1024 KiB: the same in a command's words
echo 2 ** 10                                 # 2 ** 10: no $, so text
echo Python "3.10"                           # Python 3.10: unquoted, 3.10 is an error (it reads back as 3.1)
echo hello (world!)                          # hello (world!)
$(glob *.log).len()                          # 3
for f in $(glob *.log) { echo $f $f.size() } # each log with its size in bytes
rm $(glob *.tmp)                             # a list gives one argument per item
set name = "my notes.txt"
notepad $name                                # one argument: a space never splits a value
pip install -e . >n                          # output thrown away; errors still show
git log --oneline > log.txt                  # written to a file
python -c "import sys; sys.exit(3)" || echo failed with $err.code      # failed with 3
