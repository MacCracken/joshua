#!/usr/bin/env python3
"""Holds how the port reads JSON against Python's own reader, which shares no code with it.

    scripts/oracle/texts.py PROGRAM [CASES]     so many texts (3000 otherwise), and all of EDGES
    scripts/oracle/texts.py --calls [CASES]     prints the calls, to hold two programs against each other
    scripts/oracle/texts.py --self-test         whether it lets right answers pass, and no other

PROGRAM (tests/answers.cyr) gets a line `json x:` and the bytes of a text in hexadecimal digits for each. It answers with the same value in
the one form that joshua keeps (src/json_free.cyr), x: and its bytes, or with `no` if the text is no JSON.

What is right: the grammar is RFC 8259, as Python has it, but for what Python takes besides: NaN and Infinity, and half of a pair
of surrogates. What a number is follows serde_json 1, which 0.2.0 used: whole from -2^63 to 2^64 - 1, an f64 otherwise, and refused past the
largest one. Of two names that are the same the last one counts. No more than 127 objects and lists are in each other. How an f64 is
written is Python's shortest decimal, put into serde_json's layout here."""
import json, random, subprocess, sys

DEEP = 127


class Refused(Exception):
    pass


def refuse(word):
    raise Refused(word)


def whole(digits):
    n = int(digits)
    return n if -1 << 63 <= n < 1 << 64 and digits != "-0" else real(digits)


def real(digits):
    x = float(digits)
    return refuse(digits) if x in (float("inf"), float("-inf")) else x


def number(x):
    """serde_json's layout of the shortest decimal: 1.0, 1e+16, 1.5e-6."""
    sign, text = ("-", repr(abs(x))) if str(x)[0] == "-" else ("", repr(x))
    digits, _, power = text.partition("e")
    a, _, b = digits.partition(".")
    at, all_ = len(a) + int(power or 0), (a + b)
    lead = len(all_) - len(all_.lstrip("0"))
    all_, at = all_.strip("0"), at - lead
    if not all_:
        return sign + "0.0"
    first = at - 1                                   # the power of ten of the first digit
    if -5 <= first <= 15:
        if at <= 0:
            return f"{sign}0.{'0' * -at}{all_}"
        return sign + (f"{all_[:at]}.{all_[at:]}" if len(all_) > at else all_ + "0" * (at - len(all_)) + ".0")
    return f"{sign}{all_[0]}{'.' + all_[1:] if all_[1:] else ''}e{'+' if first > 0 else ''}{first}"


def quoted(s):
    s.encode()                                       # half of a pair can't be
    return json.dumps(s, ensure_ascii=False).replace("\\u007f", "\x7f")


def form(v, deep=0):
    if isinstance(v, (list, dict)) and deep == DEEP:
        raise Refused("too deep")
    if isinstance(v, dict):
        return "{" + ",".join(f"{k}:{form(x, deep + 1)}" for k, x in sorted(((quoted(k), x) for k, x in v.items()), key=lambda m: m[0][:-1].encode())) + "}"
    if isinstance(v, list):
        return "[" + ",".join(form(x, deep + 1) for x in v) + "]"
    if isinstance(v, str):
        return quoted(v)
    return number(v) if isinstance(v, float) else json.dumps(v)


def right(text):
    """What the port has to answer."""
    try:
        return "x:" + form(json.loads(text.decode("utf-8"), parse_int=whole, parse_float=real, parse_constant=refuse)).encode().hex()
    except (Refused, ValueError, RecursionError):    # UnicodeError is a ValueError
        return "no"


# ── texts ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────

WORDS = ["tick", "kind", "", "a", "b", "ab", "a!", 'a"', "ä", "…", "𝄞", "\n", "\x01", "\x7f", "\\", "/", "Falken", "x" * 70, "\ud7ff", "\ue000"]
NUMBERS = ["0", "-0", "7", "-7", "0.1", "1.0", "1e3", "1E-3", "1.5e+300", "9007199254740993", "9223372036854775807", "9223372036854775808", "-9223372036854775808",
           "-9223372036854775809", "18446744073709551615", "18446744073709551616", "18446744073709551620", "27670116110564327424", "99999999999999999999", "100000000000000000000", "1e400", "-1e400", "1e-400", "123456789012345680.0",
           "1e15", "1e16", "0.00001", "0.000001", "5e-324", "1.7976931348623157e308", "1.7976931348623159e308", "9" * 308, "9" * 309, "0.1e1", "0e0", "-0.0", "0.30000000000000004"]


def escaped(s):
    """A text as somebody might write it, with more escapes than it needs."""
    out = ""
    for c in s:
        unit = c.encode("utf-16-be").hex()
        long = "".join("\\u" + (unit[i:i + 4].upper() if random.random() < 0.5 else unit[i:i + 4]) for i in range(0, len(unit), 4))
        short = {"\n": "\\n", '"': '\\"', "\\": "\\\\", "/": "\\/"}.get(c)
        out += long if c < " " and not short or random.random() < 0.1 else short if short and (c != "/" or random.random() < 0.5) else c
    return f'"{out}"'


def value(deep):
    blank = lambda: random.choice(("", "", "", " ", "\n", "\t \r"))
    kind = random.randrange(8 if deep else 5)
    if kind < 2:
        return random.choice(NUMBERS) if random.random() < 0.6 else repr(random.choice((random.uniform(-100, 100), random.getrandbits(66), random.random() * 10.0 ** random.randint(-30, 30))))
    if kind < 4:
        return escaped("".join(random.choices(WORDS, k=random.randint(0, 2))))
    if kind == 4:
        return random.choice(("true", "false", "null"))
    some = [value(deep - 1) for _ in range(random.randint(0, 5))]
    if kind == 5:
        return "[" + ",".join(blank() + v + blank() for v in some) + blank() + "]"
    return "{" + ",".join(blank() + escaped(random.choice(WORDS)) + blank() + ":" + blank() + v + blank() for v in some) + blank() + "}"


def spoilt(text):
    """With a byte or two taken out, put in, or changed."""
    b = bytearray(text)
    for _ in range(random.randint(1, 2)):
        at = random.randrange(len(b) + 1)
        what = random.randrange(3)
        new = random.choice(b'{}[],:"\\/0123456789-+.eEtfnul \n\x00\x1f\x7f\x80\xbf\xc0\xc3\xe2\xed\xf0\xf4\xff')
        if what == 0 and at < len(b):
            del b[at]
        elif what == 1:
            b.insert(at, new)
        elif at < len(b):
            b[at] = new
    return bytes(b)


EDGES = [t.encode() if isinstance(t, str) else t for t in (
    "", " ", "{", "[", '"', "{}", "[]", '""', "[[]", "[]]", "[,]", "[1,]", "[1 2]", "[1,,2]", "{,}", '{"a"}', '{"a":}', '{"a":1,}', '{"a" 1}', "{a:1}", "{1:1}", "{'a':1}", '{"a":1 "b":2}',
    "true", "True", "tru", "truex", "nul", "null ", "nulll", "NaN", "Infinity", "-Infinity", "-", "+1", "01", "-01", "00", ".5", "1.", "1.e3", "1e", "1e+", "0x10", "1_000", "--1", "1 ", "1\x00", "\x0c1",
    "// a\n1", "1 // a", "[1]#", '"\\x41"', '"\\u12"', '"\\u12G4"', '"\\u 123"', '"\\ud834"', '"\\udd1e"', '"\\ud834\\ud834"', '"\\ud834\\n"', '"\\ud834x"', '"\\ud834\\udd1e"', '"\\u0000"', '"\\uFFFF"', '"a\nb"', '"a\tb"', '"a\x7fb"',
    b'"\xff"', b'"\xc3"', b'"\xc3("', b'"\xc0\xaf"', b'"\xe0\x80\xaf"', b'"\xed\xa0\x80"', b'"\xf4\x90\x80\x80"', b'"\xf0\x80\x80\x80"', b'"\xf5\x80\x80\x80"', b'"\xf4\x8f\xbf\xbf"', b'"\xe2\x82', b"\xef\xbb\xbf1", b"\xc2\xa01",
    "[" * DEEP + "]" * DEEP, "[" * (DEEP + 1) + "]" * (DEEP + 1), '{"a":' * DEEP + "1" + "}" * DEEP, '{"a":' * (DEEP + 1) + "1" + "}" * (DEEP + 1), "[" * 100000,
    '{"b":1,"a":2,"b":3}', '{"b":1,"a":2,"b":3,"a":4,"b":5}', '{"a":1,"a":2}', '{"a":{"z":1,"y":2},"a":{"y":3,"x":4}}', '{"a":1,"\\u0061":2}', '{"ab":1,"a":2,"a!":3,"a\\"":4,"":5}',
    "{" + ",".join(f'"{k * 7919 % 1000}":{k}' for k in range(1000)) + "}", "[" + ",".join(NUMBERS[:18]) + "]", *NUMBERS)]


def texts(count):
    random.seed(20270103)
    out = list(EDGES)
    for _ in range(count):
        t = value(random.randint(0, 4)).encode()
        out.append(spoilt(t) if random.random() < 0.4 else t)
    return out


def calls(some):
    return "".join(f"json x:{t.hex()}\n" for t in some)


def judge(some, lines, shown=5):
    """How many answers are wrong. Prints the first few."""
    if len(lines) != len(some):
        sys.exit(f"{len(lines)} answers to {len(some)} texts")
    wrong = 0
    for t, line in zip(some, lines):
        want = right(t)
        if line.strip() != want:
            wrong += 1
            if wrong <= shown:
                show = lambda a: bytes.fromhex(a[2:]) if a.startswith("x:") else a
                print(f"{t[:200]!r}\n    is {str(show(line.strip()))[:200]}\n    and has to be {str(show(want))[:200]}")
    return wrong


def main():
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    if args[0] == "--calls":
        print(calls(texts(int(args[1]) if args[1:] else 300)), end="")
        return
    some = texts(int(args[1]) if args[1:] else 3000)
    if args[0] == "--self-test":
        good = [right(t) for t in some]
        taken = sum(a != "no" for a in good)
        bad = ["x:6e756c6c" if a == "no" else "no" for a in good]
        if judge(some, good) or not taken or taken == len(good):
            sys.exit("FAILED: right answers don't pass")
        if judge(some, bad, shown=0) != len(some):
            sys.exit("FAILED: a wrong answer passes")
        print(f"texts: {len(some)}, {taken} of them JSON")
        return
    r = subprocess.run([args[0]], input=calls(some), stdout=subprocess.PIPE, text=True)
    if r.returncode:
        sys.exit(f"{args[0]} ends with {r.returncode}")
    wrong = judge(some, r.stdout.splitlines())
    print(f"{len(some)} texts, {sum(right(t) != 'no' for t in some)} of them JSON, {wrong} answers wrong")
    sys.exit(wrong > 0)


if __name__ == "__main__":
    main()
