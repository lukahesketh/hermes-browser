import json
import os
import subprocess
from pathlib import Path

from openai import OpenAI

client = OpenAI(api_key=os.environ.get("OPENAI_API_KEY"))


BINARY = "../../target/debug/hermes-browser"


def run_tool(args: list[str]) -> str:
    result = subprocess.run([BINARY, *args], capture_output=True, text=True)
    return result.stdout.strip()


def handle_tool_call(name: str, args: dict) -> str:
    if name == "ask_user":
        print(f"\n💬 \033[92mHERMES ASKED:\033[0m {args['question']}")
        user_reply = input("👉 \033[93mYOUR RESPONSE:\033[0m ").strip()
        return f"Investigator dynamic feedback: {user_reply}"

    elif name == "facebook_search":
        return run_tool(["facebook", "user-search", args["query"]])
    elif name == "facebook_recon":
        return run_tool(["facebook", "scrape-profile", args["url"]])
    elif name == "linkedin_search":
        return run_tool(["linkedin", "search", args["query"]])
    elif name == "linkedin_recon":
        return run_tool(["linkedin", "recon", args["url"]])
    elif name == "whois":
        return run_tool(["whois", args["domain"]])
    elif name == "dns":
        return run_tool(["dns", args["domain"]])
    elif name == "nmap":
        return run_tool(["nmap", args["target"]])
    elif name == "google_search":
        return run_tool(
            ["search", args["query"], args["location"], str(args["max_pages"])]
        )
    elif name == "website_dive":
        return run_tool(["website-dive", args["url"]])
    return "Unknown tool"


def print_extracted_thoughts(content: str | None):
    """Safely extracts and prints thoughts colorized before tools execute."""
    if not content:
        return
    if "<thoughts>" in content and "</thoughts>" in content:
        try:
            start = content.index("<thoughts>") + 10
            end = content.index("</thoughts>")
            thoughts = content[start:end].strip()
            print(f"\n🧠 \033[96mCLIFFORD THOUGHT LOOP:\033[0m\n{thoughts}")
            print("\033[90m" + "-" * 50 + "\033[0m")
        except ValueError:
            pass


base_dir = Path(__file__).parent


prompt_path = base_dir / "system_prompt.md"
if prompt_path.is_file():
    system_content = prompt_path.read_text(encoding="utf-8").strip()
else:
    system_content = (
        "You are Clifford, an agentic private investigator. "
        "Wrap reasoning in <thoughts> tags before tool calls."
    )


tools_path = base_dir / "tools.json"
if tools_path.is_file():
    try:
        tools = json.loads(tools_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError:
        tools = []
else:
    tools = []


messages = [{"role": "developer", "content": system_content}]


print("Clifford Agent ready. Type your query.\n")

while True:
    user_input = input("\nYou: ").strip()
    if not user_input:
        continue
    if user_input.lower() in ["exit", "quit"]:
        break

    messages.append({"role": "user", "content": user_input})

    while True:
        api_kwargs = {
            "model": "gpt-5",
            "messages": messages,
        }

        if tools:
            api_kwargs["tools"] = tools
            api_kwargs["tool_choice"] = "auto"

        response = client.chat.completions.create(**api_kwargs)
        msg = response.choices[0].message

        print_extracted_thoughts(msg.content)

        if msg.tool_calls:
            messages.append(msg)
            for call in msg.tool_calls:
                args = json.loads(call.function.arguments)

                print(f"🛠️ [Executing Tool: {call.function.name}]")
                result = handle_tool_call(call.function.name, args)

                if call.function.name != "ask_user":
                    print(f"   ↳ [Result preview: {result[:140]}...]")

                messages.append(
                    {"role": "tool", "tool_call_id": call.id, "content": result}
                )
        else:
            clean_report = msg.content or ""
            if "</thoughts>" in clean_report:
                clean_report = clean_report.split("</thoughts>")[-1].strip()

            print(f"\nHermes:\n{clean_report}\n")
            messages.append({"role": "assistant", "content": msg.content})
            break
