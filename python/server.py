import base64
import os

import uvicorn
from fastapi import FastAPI, Request
from openai import OpenAI

app = FastAPI()
client = OpenAI(api_key=os.environ.get("OPENAI_API_KEY"))

SYSTEM_PROMPT = (
    "You are a silent data extraction tool. "
    "You respond ONLY by filling in the exact template provided by the user. "
    "Do not add, rename, reorder, or remove any fields. "
    "Do not include any preamble, explanation, or commentary. "
    "Only extract what is explicitly visible in the images. "
    "Never use prior knowledge to fill in fields. "
    "If a field is not clearly visible, write None. "
    "Never repeat a value you have already written."
)

FACEBOOK_ABOUT_PROMPT = (
    "You have been given multiple screenshots of different sections of a Facebook About page.\n"
    "Scan all images and extract biographical information into one single combined output.\n"
    "CRITICAL: Only extract information that belongs DIRECTLY to the main profile target.\n"
    "Do NOT extract the workplaces, schools, or locations of FRIENDS, followers, or 'people also viewed' sections visible in grids or sidebars.\n\n"
    "Rules:\n"
    "- Only extract what is explicitly visible across the images.\n"
    "- You may attempt to infer the targets nationality if not shown.\n"
    "- Never repeat a field value you have already written.\n"
    "- If a field is not visible in any image, write None unless it is Intelligence dump.\n"
    "- Do not add any text outside the template.\n\n"
    " FACEBOOK PROFILE INTEL \n"
    "Full name: \n"
    "Email:  \n"
    "Phone number: \n"
    "Date of Birth:      \n"
    "Gender:             \n"
    "Sexuality: \n"
    "Relationship Status: \n"
    "Country:           \n"
    "Current town/region: \n"
    "Hometown:           \n"
    "Workplace:          \n"
    "Education:          \n"
    "Languages:          \n"
    "Other Names:        \n"
    "Intelligence dump: \n"
)

FACEBOOK_TIMELINE_PROMPT = (
    "You have been given a screenshot slice of a Facebook timeline.\n"
    "Extract each visible timeline post into the template below.\n\n"
    "Rules:\n"
    "- Only extract what is explicitly visible in the image. If text is truncated (e.g., ends with 'See More'), extract only the visible portion.\n"
    "- Do not extract biographical data, sidebar widgets, or navigation menus.\n"
    "- Do not add any conversational text or commentary outside the template.\n"
    "- CRITICAL: If and only if absolutely no posts are visible in the image slice, respond with exactly: 'NO_POSTS_FOUND'. If any posts are found, do NOT include this phrase anywhere in your response.\n"
    "- Repeat the block below once per visible post.\n\n"
    "FACEBOOK TIMELINE POST\n"
    "Type: [POST or COMMENT]\n"
    "Author: \n"
    "Date: \n"
    "Content: \n"
    "---\n"
)

LINKEDIN_PROFILE_PROMPT = (
    "You are analyzing a high-resolution cropped screenshot of a LinkedIn profile introduction card.\n"
    "Extract all visible text information into a structured key-value list.\n\n"
    "Rules:\n"
    "- Only extract what is explicitly visible in the image.\n"
    "- Do not include fields for information not present in the image (like Skills or Education if they are cropped out).\n"
    "- Output ONLY the key-value pairs. No conversational filler, no markdown block wraps, no text outside the pairs.\n\n"
    "Format your response exactly like this template layout (fill in the values):\n"
    "Name: [Extract Name]\n"
    "Headline: [Extract Headline / Title]\n"
    "Location: [Extract Location]\n"
    "Current Company: [Extract Company if visible]\n"
    "Followers: [Extract follower count if visible]\n"
)


@app.post("/analyze")
async def analyze_profile(request: Request):
    form = await request.form()
    print("Form keys received:", list(form.keys()))

    user_id = form["user_id"]
    target_id = form["target_id"]
    scan_type = form["scan_type"]

    image_contents = []

    # 1. Unpack sequential arrays (like how the 'about' sections pass data)
    i = 0
    while f"files[{i}]" in form:
        file = form[f"files[{i}]"]
        image_bytes = await file.read()
        b64 = base64.b64encode(image_bytes).decode("utf-8")
        image_contents.append(
            {
                "type": "image_url",
                "image_url": {"url": f"data:image/png;base64,{b64}"},
            }
        )
        i += 1

    # 2. Unpack individual background file loads (like how your 'timeline' background tasks send data)
    if not image_contents and "file" in form:
        file = form["file"]
        image_bytes = await file.read()
        b64 = base64.b64encode(image_bytes).decode("utf-8")
        image_contents.append(
            {
                "type": "image_url",
                "image_url": {"url": f"data:image/png;base64,{b64}"},
            }
        )

    # Pick the right prompt profile mapping
    if scan_type == "about":
        if not image_contents:
            return {"status": "error", "analysis": "No images received for about scan"}
        content = [{"type": "text", "text": FACEBOOK_ABOUT_PROMPT}] + image_contents

    elif scan_type == "linkedin_profile":
        if not image_contents:
            return {
                "status": "error",
                "analysis": "No images received for linkedin scan",
            }
        content = [{"type": "text", "text": LINKEDIN_PROFILE_PROMPT}] + image_contents

    else:  # Handles timeline slices flawlessly
        if not image_contents:
            return {
                "status": "error",
                "analysis": "No images received for timeline scan",
            }
        content = [{"type": "text", "text": FACEBOOK_TIMELINE_PROMPT}] + image_contents

    try:
        completion = client.chat.completions.create(
            model="gpt-4o-mini",
            messages=[
                {"role": "system", "content": SYSTEM_PROMPT},
                {"role": "user", "content": content},
            ],
            temperature=0.1,
            max_tokens=1024,
        )
        ai_analysis = completion.choices[0].message.content
    except Exception as e:
        ai_analysis = f"Error calling OpenAI API: {str(e)}"

    return {
        "status": "success",
        "user_id": user_id,
        "target_id": target_id,
        "scan_type": scan_type,
        "analysis": ai_analysis,
    }


if __name__ == "__main__":
    uvicorn.run(app, host="127.0.0.1", port=8000)
