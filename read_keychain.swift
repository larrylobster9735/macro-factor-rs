import Foundation
import Security

let accounts = [
    "uD8c4waIBYfIwDhtPGY3AT7KTxD2",  // user ID from plist
    "firebase_auth_1_122915645538:ios:88bc57c3d5ec0262b8c93b_firebase_user",
]

let service = "firebase_auth_1_122915645538:ios:88bc57c3d5ec0262b8c93b"

// First try: query with just service, one result, return data
let query1: [String: Any] = [
    kSecClass as String: kSecClassGenericPassword,
    kSecAttrService as String: service,
    kSecReturnData as String: true,
    kSecReturnAttributes as String: true,
    kSecMatchLimit as String: kSecMatchLimitOne,
    kSecAttrSynchronizable as String: kSecAttrSynchronizableAny
]

var result1: CFTypeRef?
let status1 = SecItemCopyMatching(query1 as CFDictionary, &result1)
print("Query (service only, one): status=\(status1)")
if status1 == errSecSuccess, let item = result1 as? [String: Any] {
    let account = item[kSecAttrAccount as String] as? String ?? "(none)"
    let ag = item[kSecAttrAccessGroup as String] as? String ?? "(none)"
    print("  Account: \(account), AccessGroup: \(ag)")
    if let data = item[kSecValueData as String] as? Data,
       let val = String(data: data, encoding: .utf8) {
        print("  Value length: \(val.count)")
        print("  Value: \(val)")
    }
}

// Try each known account
for acct in accounts {
    let query: [String: Any] = [
        kSecClass as String: kSecClassGenericPassword,
        kSecAttrService as String: service,
        kSecAttrAccount as String: acct,
        kSecReturnData as String: true,
        kSecMatchLimit as String: kSecMatchLimitOne,
        kSecAttrSynchronizable as String: kSecAttrSynchronizableAny
    ]

    var result: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &result)
    print("Query (account=\(acct)): status=\(status)")
    if status == errSecSuccess, let data = result as? Data,
       let val = String(data: data, encoding: .utf8) {
        print("  Value: \(val)")
    }
}
