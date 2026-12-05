// The network only: what it asks and how it reads the answers is Core's

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

/// Shown as it is
struct Failure: LocalizedError {
    let errorDescription: String?

    init(_ message: String) {
        errorDescription = message
    }
}

enum Fetch {
    /// As INSPIRE asks of its clients
    private static let userAgent: String = {
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
        return "Refdir/\(version) (iOS; https://github.com/xiupos/refdir)"
    }()

    /// Without a cache: INSPIRE's and doi.org's, 30 seconds; arXiv's, 5 minutes
    private static let short = session(30)
    private static let long = session(300)

    private static func session(_ seconds: Double) -> URLSession {
        let config = URLSessionConfiguration.ephemeral
        config.urlCache = nil
        config.requestCachePolicy = .reloadIgnoringLocalCacheData
        config.timeoutIntervalForResource = seconds
        config.httpAdditionalHeaders = ["User-Agent": userAgent]
        return URLSession(configuration: config)
    }

    /// INSPIRE's, else doi.org's for a DOI
    static func find(_ id: String) async throws -> Bib {
        let q = inspireQuery(id)
        if let bib = try await inspire(q, id) { return bib }
        guard let doi = doiOf(query: q) else { throw Failure("INSPIRE finds nothing for \(id.trimmed).") }
        return try await fromDOI(doi)
    }

    private static func inspire(_ q: String, _ id: String) async throws -> Bib? {
        let url = URL(string: "https://inspirehep.net/api/literature?q=\(percentEncoded(q))&size=2&format=bibtex")!
        let found = try parse(await get(url))
        guard found.count <= 1 else { throw Failure("INSPIRE finds more than one paper for \(id.trimmed).") }
        return found.first
    }

    /// Months as macros
    private static func fromDOI(_ doi: String) async throws -> Bib {
        let path = doi.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? doi
        guard let url = URL(string: "https://doi.org/\(path)") else { throw Failure("\(doi) is not a DOI.") }
        guard let bib = try parse(await get(url, accept: "application/x-bibtex")).first else {
            throw Failure("doi.org has no BibTeX for \(doi).")
        }
        return normalizeMonths(bib)
    }

    /// Only INSPIRE's: doi.org's BibTeX may lack what the entry has
    static func again(_ entry: Entry) async throws -> Bib {
        guard let q = paperQuery(entry.bib) else { throw Failure("It has no arXiv number or DOI.") }
        guard let bib = try await inspire(q, q) else { throw Failure("INSPIRE does not have it.") }
        return try keepingOwn(bib, of: entry)
    }

    /// As `<arXiv number>.pdf`
    static func pdf(_ entry: Entry) async throws -> URL {
        guard let arxiv = entry.bib.get("eprint"),
              let url = URL(string: "https://arxiv.org/pdf/\(arxiv)") else { throw Failure("It has no arXiv number.") }
        let data = try await get(url, session: long)
        guard data.starts(with: Data("%PDF-".utf8)) else { throw Failure("arXiv gave no PDF.") }
        return try entry.addFile(arxiv.replacingOccurrences(of: "/", with: "-") + ".pdf", data)
    }

    private static func parse(_ data: Data) throws -> [Bib] {
        try Bib.parse(String(decoding: data, as: UTF8.self))
    }

    /// Errors are short and name the host; details go to the console
    private static func get(_ url: URL, accept: String? = nil, session: URLSession = short) async throws -> Data {
        var request = URLRequest(url: url)
        if let accept { request.setValue(accept, forHTTPHeaderField: "Accept") }
        let host = url.host ?? url.absoluteString
        let data: Data
        let response: URLResponse
        do {
            (data, response) = try await session.data(for: request)
        } catch {
            print("\(url): \(error)")
            throw Failure("\(host) cannot be reached.")
        }
        switch (response as? HTTPURLResponse)?.statusCode ?? 0 {
        case 200..<300: return data
        case 404: throw Failure("\(host) does not have it.")
        case let code: throw Failure("\(host) answered with error \(code).")
        }
    }
}
