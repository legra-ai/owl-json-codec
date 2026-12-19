"""Check that the documentation shows every example and links to site pages."""

from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
PAGES = [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md")), *sorted((ROOT / "spec").glob("*.md"))]
DEFINITIONS = sorted((ROOT / "publication").rglob("*.ttl"))
REPOSITORY_FILE = re.compile(r"https://github\.com/legra-ai/owl-json-codec/(?:blob|tree|raw)/[^\s)>\"]*")
INCLUDE = re.compile(r'^ {4}\{% include-markdown "([^"]+)" %\}$', re.MULTILINE)
SITE_PAGE = re.compile(r"https://legra-ai\.github\.io/owl-json-codec/docs/([a-z-]+)/")


class DocumentationTests(unittest.TestCase):
    def test_no_page_links_to_a_repository_file_on_github(self):
        for path in [*PAGES, *DEFINITIONS]:
            found = REPOSITORY_FILE.findall(path.read_text())
            self.assertEqual(found, [], f"{path.relative_to(ROOT)} links to GitHub files")

    def test_every_example_is_shown_exactly_once(self):
        shown = [
            name
            for page in sorted((ROOT / "docs").glob("*.md"))
            for name in INCLUDE.findall(page.read_text())
        ]
        examples = sorted(
            path.relative_to(ROOT).as_posix() for path in (ROOT / "examples").rglob("*.owj*")
        )
        self.assertEqual(sorted(shown), examples)

    def test_every_invalid_example_is_listed_with_its_error_code(self):
        page = (ROOT / "docs/invalid-examples.md").read_text()
        for path in sorted((ROOT / "examples/invalid").glob("*.owjl")):
            anchor = re.sub(r"[^a-z0-9_-]", "", path.name.lower())
            self.assertIn(f"| [`{path.name}`](#{anchor}) | `{path.name[:3]}` |", page)
            self.assertIn(f"## {path.name}\n\nExpected error: `{path.name[:3]}`.", page)

    def test_links_to_documentation_pages_name_existing_pages(self):
        for path in PAGES:
            for name in SITE_PAGE.findall(path.read_text()):
                self.assertTrue((ROOT / "docs" / f"{name}.md").is_file(), f"{path.name}: {name}")


if __name__ == "__main__":
    unittest.main()
