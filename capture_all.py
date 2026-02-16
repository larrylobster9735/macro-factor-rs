"""mitmproxy addon that logs all requests and captures Firebase refresh token.

Run with: mitmdump -s capture_all.py --ignore-hosts '.*apple\\.com|.*icloud\\.com'
"""
import json


def request(flow):
    print(f">> {flow.request.method} {flow.request.url[:120]}")


def response(flow):
    print(f"<< {flow.response.status_code} {flow.request.url[:120]}")

    # Check for Firebase token in securetoken or identitytoolkit responses
    is_token_endpoint = (
        "securetoken.googleapis.com" in flow.request.host
        or "identitytoolkit" in flow.request.url
        or "verifyAssertion" in flow.request.url
    )

    if is_token_endpoint and flow.response and flow.response.content:
        print("\n" + "=" * 60)
        print(f"CAPTURED Firebase auth response from {flow.request.url[:80]}")
        print("=" * 60)
        try:
            body = json.loads(flow.response.get_text())
            refresh_token = body.get("refreshToken") or body.get("refresh_token", "")
            user_id = body.get("localId") or body.get("user_id", "")
            id_token = body.get("idToken") or body.get("id_token", "")

            print(f"User ID: {user_id}")
            print(f"Refresh Token: {refresh_token[:20]}...{refresh_token[-20:]}" if refresh_token else "No refresh token")
            print(f"ID Token present: {bool(id_token)}")

            if refresh_token:
                with open("refresh_token.txt", "w") as f:
                    f.write(refresh_token)
                print("\nSaved refresh token to refresh_token.txt")

            # Also save full response for debugging
            with open("auth_response.json", "w") as f:
                json.dump(body, f, indent=2)
            print("Saved full response to auth_response.json")
        except Exception as e:
            print(f"Error: {e}")
            print(flow.response.get_text()[:500])
        print("=" * 60 + "\n")
