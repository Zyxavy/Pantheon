"""Exercise the installed Rust server without printing local filenames."""
import asyncio
import os
import sys
import tempfile
import time
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client


async def main():
    params = StdioServerParameters(command=sys.argv[1], env={
        "PAN_WINDOWS_DIR": os.environ["PAN_WINDOWS_DIR"],
    })
    async with stdio_client(params) as pipes, ClientSession(*pipes) as client:
        await client.initialize()
        assert [t.name for t in (await client.list_tools()).tools] == ["everything_search"]

        async def lookup(query, **options):
            start = time.monotonic()
            result = await client.call_tool("everything_search", {"query": query, **options})
            assert not result.isError, result.content[0].text
            data = result.structuredContent
            print(options.get("scope", "device"), round(time.monotonic()-start, 3), len(data["paths"]), data["incomplete"], flush=True)
            return data

        for args in [{"scope": "other"}, {"limit": 21}, {"limit": 0}, {"query": "../test"}]:
            try:
                result = await client.call_tool("everything_search", {"query": "pan", **args})
            except Exception as error:
                assert "invalid" in str(error).lower(), type(error)
            else:
                assert result.isError
        for name in ["pan-test.pdf", "pan-outside.txt", "Pan report 预算.txt", "notepad.exe"]:
            result = await lookup(name, scope="windows", exact=True)
            assert result["paths"] and all(p.split("\\")[-1].lower() == name.lower() for p in result["paths"])
        result = await lookup("pan-test", scope="windows", extension="pdf")
        assert any(p.endswith("pan-test.pdf") for p in result["paths"])
        assert (await lookup("notepad", scope="windows", limit=1))["truncated"]
        with tempfile.TemporaryDirectory(dir=Path.home()) as folder:
            fixture = Path(folder) / "pan-outside.txt"
            fixture.touch()
            result = await lookup(fixture.name, scope="device", exact=True)
            assert str(fixture) in result["paths"]
            assert any(p.endswith("\\pan-outside.txt") for p in result["paths"])
            assert (await lookup(fixture.name, scope="wsl", exact=True))["paths"] == [str(fixture)]
        if "--rank" in sys.argv:
            with tempfile.TemporaryDirectory(dir=Path.home()) as folder:
                for name in ["cooking dinner", "car repair", "beach holiday"]:
                    (Path(folder) / f"panrankfixture {name}.txt").touch()
                for topic, expected in [("vehicle maintenance", "car repair"), ("food recipes", "cooking dinner")]:
                    data = await lookup("panrankfixture", scope="wsl", rank_by=topic, limit=1)
                    assert data["truncated"] and "unavailable" not in data["display"]
                    assert data["paths"] == [str(Path(folder) / f"panrankfixture {expected}.txt")]
        print("All checks passed.")


asyncio.run(main())
