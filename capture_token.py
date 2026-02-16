"""mitmproxy addon to capture Firebase refresh token.

Run with:
  mitmproxy -s capture_token.py

Then open MacroFactor on your phone (with proxy configured).
The app will hit securetoken.googleapis.com to refresh its ID token,
and this script will print the refresh token.
"""
import json


def response(flow):
    if "securetoken.googleapis.com" not in flow.request.host:
        return

    print("\n" + "=" * 60)
    print("CAPTURED Firebase token refresh!")
    print("=" * 60)

    # The response contains the refresh token
    if flow.response and flow.response.content:
        try:
            body = json.loads(flow.response.get_text())
            refresh_token = body.get("refresh_token", "")
            user_id = body.get("user_id", "")
            print(f"User ID: {user_id}")
            print(f"Refresh Token: {refresh_token}")

            # Also save to file for convenience
            with open("refresh_token.txt", "w") as f:
                f.write(refresh_token)
            print("\nSaved to refresh_token.txt")
        except Exception as e:
            print(f"Error parsing response: {e}")
            print(flow.response.get_text()[:500])

    print("=" * 60 + "\n")
