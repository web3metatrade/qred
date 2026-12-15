# SPDX-License-Identifier: LGPL-3.0-or-later
# QRED-002 C99 Zero-Dependency Library Makefile
# Author: Alex Patrut (https://patrut.com)

CC      ?= cc
CFLAGS  ?= -std=c99 -O2 -Wall -Wextra -Werror -Iinclude
AR      ?= ar

.PHONY: all lib test clean

all: lib

libqred.a: src/qred.c include/qred.h
	$(CC) $(CFLAGS) -c src/qred.c -o qred.o
	$(AR) rcs $@ qred.o

lib: libqred.a

test: src/qred.c test/test_conformance.c include/qred.h
	$(CC) $(CFLAGS) src/qred.c test/test_conformance.c -o test_conformance
	./test_conformance
	@rm -f test_conformance

clean:
	rm -f qred.o libqred.a test_conformance
