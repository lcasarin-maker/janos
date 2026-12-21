#!/usr/bin/env python3
"""Check the integrity and completeness of the reviewed documentary snapshot."""

from hashlib import sha256
from pathlib import Path
import re
import sys


SOURCE_COMMIT = "9eb9ac41d8907267b3b04331a4196c3e581204d3"
RECORD_DATE = "2026-12-21 UTC"
DONORS = {
    "Codex": ("codex.md", "a427ba2e55fe4f5e968a9e7a9f7ba48a0d952ca1"),
    "OpenCode": ("opencode.md", "b337d116106791f40873872788b24befca4e1736"),
    "MCP Agent Mail Rust": ("mcp-agent-mail.md", "7152bcfcbfc91c35888c5947aab5d6bcafd57abf"),
    "Symphony": ("symphony.md", "be10a1b79df723d6d7612b5651c8522704dafb2e"),
    "ACP": ("acp.md", "0514d64fa228df0b9def0446829d49046fc2e0f4"),
    "A2A": ("a2a.md", "bdd9c9edfaeb11c33714fee059bd73c65ddda4d9"),
    "Temporal": ("temporal.md", "498fe258b86612f1001b8aebc0567997ab634265"),
}

# Reviewed report bytes and matrix projections from the inherited snapshot.
REPORTS = {
    "procedencia-identidad.md": (
        "F63E85C39D5F", 1,
        "1e6adf5dc7c59285c861fa87a9e7e4392d3d36026460cbe08c929e6b91ae79ef",
        "82335f2bab8d05351ab33e687ae3724560c269131c6ec5393763062fa6f896e9",
        8,
    ),
    "consentimiento-alcance-aislamiento.md": (
        "6BA7B71D29B2", 2,
        "db7adc1e8ba3aad075bdaa0925f3b3ce213f9a371d5e08e4c9aef165f791c0b5",
        "48e5debaf3d322814176e59ff062cfc04c3e6c5c4c2f058bb2663b4499ed9f21",
        4,
    ),
    "estado-recibos.md": (
        "4056EA9B76FD", 3,
        "74781f85c57c2671079e4c3d2a6e02d778500a1680baa9dce879f09fc6423b3b",
        "606e938713878a0df23ad14e52bd30c8d8675d41d8b43c33a760227d18650d2e",
        5,
    ),
    "interrupcion-recuperacion.md": (
        "8C74367EB619", 4,
        "9b3d1eadca41820cbcdb61e8b6e77c8df8e67bcf8cb3081cac178784e0d4fdbe",
        "e297cdbf2ff08def1bd5b263293007fd7ab662fccea4462f170ff38574af10c9",
        5,
    ),
    "compatibilidad-licencias-mantenimiento.md": (
        "56BB59AD292C", 5,
        "b945ebd7dc44e20ad450d5f3e36d93bb074f9a06ae940e4d58d8b91b4953a121",
        "ae9cbb7c6da00017054a4feba7f354ba286b21886769ae8ee42b2a6b3ad379e1",
        6,
    ),
    "calidad-privacidad.md": (
        "C84879F70C55", 6,
        "5817782fdd031fb91b8ccc200ce0072062b6dbba2ac6d6230558b3f24bceac16",
        "812fcf0b59759d5fc5cde943cacf1b4281835b7ef9089abe90df05a0ff50be7b",
        5,
    ),
}
DIMENSIONS = ("COS", "MAD", "LIC-INF-TOS", "DOM", "EVI")
DIMENSIONS_HASH = "33e6f5dbdcda76092641a1ed4f80e08b542a17ee8f50df6eb4c1052bc901bbef"


class SnapshotError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise SnapshotError(message)


def section(document, heading):
    parts = document.split(f"## {heading}\n")
    require(len(parts) == 2, f"Missing or duplicate section: {heading}")
    return parts[1].split("\n## ", 1)[0].strip()


def table_rows(document, width):
    lines = document.splitlines()
    start = next((index for index, line in enumerate(lines) if line.startswith("|")), None)
    require(start is not None, "Missing table")
    table = []
    for line in lines[start:]:
        if not line.startswith("|"):
            break
        row = [cell.strip() for cell in line.strip("|").split("|")]
        require(len(row) == width and all(row), f"Missing or unexpected table fields: {line}")
        table.append(row)
    require(len(table) >= 2, "Missing table header or separator")
    require(all(re.fullmatch(r":?-+:?", cell) for cell in table[1]), "Invalid table separator")
    return table[2:]


def check_donors(names, label):
    require(len(names) == len(set(names)), f"Duplicate donor: {label}")
    require(set(names) == set(DONORS), f"Missing or unexpected donor: {label}")


def check_matrix(matrix, case_id, column, projection_hash):
    require(SOURCE_COMMIT in matrix and RECORD_DATE in matrix, "Incorrect matrix source commit or date")
    sources = section(matrix, "Fuentes fijadas")
    for name in ("Fuentes", "Mecanismos", "Limitaciones", "Plano A", "Actividad y recepción de contribuciones"):
        require(name in sources, f"Missing matrix source section reference: {name}")
    rows = table_rows(sources, 4)
    check_donors([row[0] for row in rows], "matrix sources")
    for donor, record, pin, date in rows:
        expected_record, expected_pin = DONORS[donor]
        require(
            (record, pin, date) == (f"`{expected_record}`", f"`{expected_pin}`", f"{RECORD_DATE} (antecedente)"),
            f"Incorrect matrix source metadata: {donor}",
        )

    index = table_rows(section(matrix, "Índice de casos"), 3)
    require(sorted(row[0] for row in index) == list("123456"), "Missing or duplicate matrix case")
    case_link = f"[JANOS-HARVEST-{case_id}](../../done/JANOS-HARVEST-{case_id}.md)"
    require(any(row[:2] == [str(column), case_link] for row in index), f"Incorrect matrix case link: {case_id}")

    rows = table_rows(section(matrix, "Reconciliación por mecanismo"), 7)
    check_donors([row[0] for row in rows], "matrix mechanism rows")
    projection = "\n".join(f"{row[0]}|{row[column]}" for row in rows)
    require(sha256(projection.encode()).hexdigest() == projection_hash, f"Reviewed matrix column changed: {column}")
    dimensions = section(matrix, "Dimensiones de evaluación")
    require(sha256(dimensions.encode()).hexdigest() == DIMENSIONS_HASH, "Reviewed matrix dimensions changed")


def normalize_donor(cell):
    donor = cell.split(" — ", 1)[0]
    return "MCP Agent Mail Rust" if donor == "MCP Agent Mail" else donor


def check_report(report, column, digest, width):
    raw = report.read_bytes()
    require(sha256(raw).hexdigest() == digest, f"Reviewed report changed: {report.name}")
    document = raw.decode("utf-8")
    require(SOURCE_COMMIT in document, f"Incorrect report source commit: {report.name}")
    rows = table_rows(document, width)
    check_donors([normalize_donor(row[0]) for row in rows], report.name)
    headings = {2: "Dimensiones del plano A", 3: "Dimensiones del plano A",
                4: "Dimensiones del plano A", 6: "Dimensiones de evaluación"}
    dimensions = section(document, headings.get(column, "Dimensiones y límites"))
    require(all(dimension in dimensions for dimension in DIMENSIONS), f"Missing report dimensions: {report.name}")
    dimension_lines = {}
    if column in headings:
        dimension_rows = table_rows(dimensions, 6)
        check_donors([normalize_donor(row[0]) for row in dimension_rows], "report dimensions")
        dimension_lines = {normalize_donor(row[0]): " | ".join(row) for row in dimension_rows}
    references = {
        1: ("Fuentes", "Plano A"),
        2: ("Fuentes", "Mecanismos", "Limitaciones"),
        3: ("Mecanismos",),
        4: ("Fuentes", "Mecanismos", "Limitaciones"),
        5: ("Fuentes", "Plano A"),
        6: ("Plano A", "Mecanismos", "Limitaciones"),
    }
    for row in rows:
        donor = normalize_donor(row[0])
        record, pin = DONORS[donor]
        line = " | ".join(row)
        require(record in line and pin in line, f"Incorrect report pin or record: {donor}")
        if column in (1, 3, 4):
            date_valid = re.search(r"2026-\d{2}-\d{2} \d{2}:\d{2}:\d{2}", line)
        elif column == 2:
            date_valid = "2026-12-21" in line and RECORD_DATE in document
        else:
            date_valid = RECORD_DATE in line
        require(date_valid, f"Missing report date: {donor}")
        require(all(reference in line for reference in references[column]), f"Missing report sections: {donor}")
        if column == 3:
            line += " | " + dimension_lines[donor]
        require(all(re.search(rf"\b{label}\b", line) for label in "DIU"), f"Missing report D/I/U: {donor}")


def main(argv):
    if len(argv) != 2 or Path(argv[1]).name not in REPORTS:
        print("Usage: check_documentary_snapshot.py MATRIX REPORT", file=sys.stderr)
        return 2
    matrix, report = map(Path, argv)
    case_id, column, digest, projection_hash, width = REPORTS[report.name]
    try:
        check_matrix(matrix.read_text(encoding="utf-8"), case_id, column, projection_hash)
        check_report(report, column, digest, width)
    except (OSError, UnicodeError, SnapshotError) as error:
        print(f"FAIL {case_id}: {error}", file=sys.stderr)
        return 1
    print(f"PASS {case_id}: 7/7 unique donors, pins, dates, sections, D/I/U, five dimensions, reviewed snapshot intact")
    print("Scope: offline integrity and completeness; semantic conclusions rely on independent documentary review.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
