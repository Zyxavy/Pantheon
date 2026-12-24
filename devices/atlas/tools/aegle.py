"""Aegle: ONNX CPU OCR specialist for Atlas (images and PDFs via RapidOCR + pypdfium2)."""

from __future__ import annotations

import argparse
import io
import json
import pathlib
import sys


def ocr_image(engine, image_input):
    result, _ = engine(image_input)
    if not result:
        return []
    return [
        {"text": line[1], "confidence": round(float(line[2]), 4)}
        for line in result
        if len(line) >= 3
    ]


def process_file(path: pathlib.Path, dpi: int) -> list[dict]:
    from rapidocr_onnxruntime import RapidOCR

    engine = RapidOCR()
    suffix = path.suffix.lower()
    if suffix == ".pdf":
        import pypdfium2 as pdfium

        doc = pdfium.PdfDocument(str(path))
        scale = dpi / 72.0
        pages = []
        for idx, page in enumerate(doc, start=1):
            bitmap = page.render(scale=scale)
            pil_img = bitmap.to_pil()
            buf = io.BytesIO()
            pil_img.save(buf, format="PNG")
            pages.append({"page": idx, "lines": ocr_image(engine, buf.getvalue())})
        return pages
    return [{"page": 1, "lines": ocr_image(engine, str(path))}]


def main() -> int:
    parser = argparse.ArgumentParser(description="Extract text from an image or PDF on CPU via ONNX.")
    parser.add_argument("path", type=pathlib.Path, help="Path to an image or PDF file")
    parser.add_argument("--dpi", type=int, default=150, help="Render DPI for PDF pages (default: 150)")
    parser.add_argument("--json", action="store_true", dest="as_json", help="Emit JSON output")
    args = parser.parse_args()

    if not args.path.is_file():
        print(f"File not found: {args.path}", file=sys.stderr)
        return 1

    pages = process_file(args.path, args.dpi)
    if args.as_json:
        print(json.dumps({"file": args.path.name, "pages": pages}, ensure_ascii=False, indent=2))
        return 0

    for page in pages:
        if len(pages) > 1:
            print(f"--- Page {page['page']} ---")
        for line in page["lines"]:
            print(line["text"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
