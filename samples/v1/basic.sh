#!/bin/bash

clear
echo "List of variables:"
#set
echo

echo "Change variables"
set name = John
set name = Jane
cd .
echo

echo "Use variables"
echo $"Name: {name}"
echo $"PWD: {PWD}"
echo
sleep 1000

echo "List of variables:"
#set
echo

echo "Done"
