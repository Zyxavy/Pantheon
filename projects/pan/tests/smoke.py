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
        tools = (await client.list_tools()).tools
        tool_names = {t.name for t in tools}
        assert tool_names == {"everything_search", "disk_usage", "semantic_rank"}, tool_names
        es_tool = next(t for t in tools if t.name == "everything_search")
        assert {"query", "scope"} <= set(es_tool.inputSchema["required"])

        async def lookup(query, **options):
            start = time.monotonic()
            result = await client.call_tool("everything_search", {"query": query, **options})
            assert not result.isError, result.content[0].text
            data = result.structuredContent
            print(options.get("scope", "device"), round(time.monotonic()-start, 3), len(data["paths"]), data["incomplete"], flush=True)
            assert data["returned_count"] == len(data["paths"])
            if not options.get("include_paths"):
                assert all("/" not in path and "\\" not in path for path in data["paths"])
            return data

        for args in [{"scope": "other"}, {"limit": 21}, {"limit": 0}, {"query": "../test"}]:
            try:
                result = await client.call_tool("everything_search", {"query": "pan", "scope": "windows", **args})
            except Exception as error:
                assert "invalid" in str(error).lower(), type(error)
            else:
                assert result.isError
        for name in ["pan-test.pdf", "pan-outside.txt", "Pan report 预算.txt", "notepad.exe"]:
            result = await lookup(name, scope="windows", exact=True)
            assert result["paths"] and all(p.split("\\")[-1].lower() == name.lower() for p in result["paths"])
        result = await lookup("pan-test", scope="windows", extension="pdf")
        assert any(p.endswith("pan-test.pdf") for p in result["paths"])
        limited = await lookup("notepad", scope="windows", limit=1)
        assert limited["truncated"] and "More matches available." in limited["warnings"]
        assert all(warning in limited["display"] for warning in limited["warnings"])
        with tempfile.TemporaryDirectory(dir=Path.home()) as folder:
            fixture = Path(folder) / "pan-outside.txt"
            fixture.write_bytes(b"x" * 2048)
            result = await lookup(fixture.name, scope="device", exact=True, include_paths=True)
            assert str(fixture) in result["paths"]
            assert any(p.endswith("\\pan-outside.txt") for p in result["paths"])
            assert (await lookup(fixture.name, scope="wsl", exact=True, include_paths=True))["paths"] == [str(fixture)]

            du = await client.call_tool("disk_usage", {"path": folder, "limit": 5})
            assert not du.isError, du.content[0].text
            du_data = du.structuredContent
            assert du_data["total_bytes"] == 2048
            assert du_data["entries"][0]["name"] == "pan-outside.txt"
        if "--rank" in sys.argv:
            with tempfile.TemporaryDirectory(dir=Path.home()) as folder:
                for name in ["cooking dinner", "car repair", "beach holiday"]:
                    (Path(folder) / f"panrankfixture {name}.txt").touch()
                for topic, expected in [("vehicle maintenance", "car repair"), ("food recipes", "cooking dinner")]:
                    data = await lookup("panrankfixture", scope="wsl", rank_by=topic, limit=1)
                    assert data["truncated"] and "unavailable" not in data["display"]
                    assert data["paths"] == [f"panrankfixture {expected}.txt"]
            sr = await client.call_tool("semantic_rank", {
                "query": "Linux battery tuning and idle sleep",
                "items": [
                    "Tomato pasta recipe with fresh basil",
                    "Idle sleep frees 4.3 GiB RAM after 600 seconds on battery",
                    "Quarterly travel expense reimbursement form",
                ],
                "limit": 2,
            })
            assert not sr.isError, sr.content[0].text
            sr_data = sr.structuredContent
            assert sr_data["results"][0]["index"] == 1
            print("semantic_rank", sr_data["worker_ms"], "ms", flush=True)
        print("All checks passed.")


asyncio.run(main())
