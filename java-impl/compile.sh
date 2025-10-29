#!/bin/bash
# Скрипт для компіляції програм на CyberL

if [ $# -eq 0 ]; then
    echo "Використання: ./compile.sh <input.cyberl>"
    echo "Приклад: ./compile.sh test.cyberl"
    exit 1
fi

INPUT_FILE="$1"

if [ ! -f "$INPUT_FILE" ]; then
    echo "Помилка: файл '$INPUT_FILE' не знайдено"
    exit 1
fi

echo "=== Компіляція CyberL -> C ==="
java -jar target/cyberl-compiler-1.0.0-jar-with-dependencies.jar "$INPUT_FILE"

if [ $? -ne 0 ]; then
    echo "Помилка компіляції CyberL"
    exit 1
fi

echo ""
echo "=== Компіляція C -> виконуваний файл ==="
gcc out.c -o program

if [ $? -ne 0 ]; then
    echo "Помилка компіляції C"
    exit 1
fi

echo ""
echo "=== Запуск програми ==="
./program

echo ""
echo "=== Завершено ==="

