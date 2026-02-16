"""mitmproxy script to export flows as JSON. Run with:
   mitmdump -r captured_flows --no-server -q -s export_flows.py
"""
import json
import os

OUTPUT = os.path.join(os.path.dirname(__file__), "flows.json")
flows = []

def response(flow):
    req = flow.request
    resp = flow.response

    entry = {
        "method": req.method,
        "url": req.url,
        "host": req.host,
        "path": req.path,
        "request_headers": dict(req.headers),
        "request_content_type": req.headers.get("content-type", ""),
        "status_code": resp.status_code if resp else None,
        "response_headers": dict(resp.headers) if resp else {},
        "response_content_type": resp.headers.get("content-type", "") if resp else "",
    }

    # Include request body for POST/PUT/PATCH
    if req.method in ("POST", "PUT", "PATCH") and req.content:
        try:
            entry["request_body"] = json.loads(req.get_text())
        except Exception:
            entry["request_body"] = req.get_text()[:2000]

    # Include response body (truncated for large responses)
    if resp and resp.content:
        try:
            body = resp.get_text()
            try:
                entry["response_body"] = json.loads(body)
            except Exception:
                entry["response_body"] = body[:2000]
        except Exception:
            entry["response_body"] = f"<binary {len(resp.content)} bytes>"

    flows.append(entry)

def done():
    with open(OUTPUT, "w") as f:
        json.dump(flows, f, indent=2, default=str)
    print(f"Exported {len(flows)} flows to {OUTPUT}")
