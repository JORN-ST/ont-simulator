// Symulator jednego ONT w C++23, libtrModern kodek i model
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include <string>
#include <thread>
#include <unistd.h>
#include <netdb.h>
#include <sys/socket.h>
#include "libtrModern/codec.hpp"
#include "libtrModern/version.h"
#include "libtrModern/model_generated.hpp"

static std::string http_post(const std::string& host, int port,
                             const std::string& path, const std::string& body,
                             const std::string& ctype) {
    addrinfo hints{}, *res = nullptr;
    hints.ai_socktype = SOCK_STREAM;
    if (getaddrinfo(host.c_str(), std::to_string(port).c_str(), &hints, &res) != 0)
        return {};
    int fd = socket(res->ai_family, res->ai_socktype, res->ai_protocol);
    if (fd < 0 || connect(fd, res->ai_addr, res->ai_addrlen) != 0) {
        if (fd >= 0) close(fd);
        freeaddrinfo(res);
        return {};
    }
    freeaddrinfo(res);
    std::string req = "POST " + path + " HTTP/1.1\r\nHost: " + host +
        "\r\nContent-Type: " + ctype + "\r\nContent-Length: " +
        std::to_string(body.size()) + "\r\nConnection: close\r\n\r\n" + body;
    send(fd, req.data(), req.size(), 0);
    std::string resp;
    char buf[4096];
    ssize_t n;
    while ((n = recv(fd, buf, sizeof(buf), 0)) > 0) resp.append(buf, n);
    close(fd);
    auto pos = resp.find("\r\n\r\n");
    return pos == std::string::npos ? resp : resp.substr(pos + 4);
}

// Pseudo-true value for a model parameter, deterministic by path hash
static std::string pseudo_value(const trmodern::ParamDesc& p, std::mt19937& rng) {
    std::string path(p.path);
    auto has = [&](const char* k) { return path.find(k) != std::string::npos; };
    if (has("Enable")) return (rng() % 2) ? "true" : "false";
    if (has("IPAddress")) return "192.168.1." + std::to_string(1 + rng() % 250);
    if (has("MACAddress")) {
        char b[32]; std::snprintf(b, sizeof(b), "27:A7:1C:%02X:%02X:%02X",
            rng() % 256, rng() % 256, rng() % 256); return b;
    }
    if (has("SSID")) return "libtrModern-" + std::to_string(rng() % 100);
    if (has("SerialNumber")) return "000000000001";
    if (has("Manufacturer")) return "libtrModern";
    if (has("ModelName")) return "RTL960-ONT";
    if (has("SoftwareVersion")) return "0.2.0";
    if (has("HardwareVersion")) return "1.0";
    if (has("Temperature") || has("Temp")) return std::to_string(35 + rng() % 30);
    if (has("Power") || has("RSSI") || has("Signal")) return std::to_string(-28 + (int)(rng() % 12));
    if (has("Uptime")) return std::to_string(rng() % 2592000);
    if (has("Count") || has("Errors") || has("Packets") || has("Bytes"))
        return std::to_string(rng() % 1000000);
    if (has("VLAN")) return std::to_string(1 + rng() % 4094);
    if (has("Channel")) return std::to_string(1 + rng() % 13);
    if (has("Rate") || has("Speed")) return std::to_string(100 * (1 + rng() % 25));
    return "value-" + std::to_string(rng() % 10000);
}

int main(int argc, char** argv) {
    std::string host = "127.0.0.1";
    int port = 8080, interval = 5;
    std::string serial = "000001-ONT-000000000001";
    for (int i = 1; i + 1 < argc; i += 2) {
        if (!std::strcmp(argv[i], "-host")) host = argv[i + 1];
        else if (!std::strcmp(argv[i], "-port")) port = std::atoi(argv[i + 1]);
        else if (!std::strcmp(argv[i], "-serial")) serial = argv[i + 1];
        else if (!std::strcmp(argv[i], "-interval")) interval = std::atoi(argv[i + 1]);
    }
    std::string oui = serial.substr(0, 6), sn = serial.substr(11);
    std::printf("ONT simulator C++23 %s -> %s:%d, libtrModern %s codec %d, model %zu params\n",
                serial.c_str(), host.c_str(), port, trmodern_version(),
                trmodern_codec_version(), trmodern::kParams.size());
    std::mt19937 rng{std::random_device{}()};
    auto start = std::chrono::steady_clock::now();
    {
        std::string json = "{\"device\":\"" + serial + "\",\"values\":{";
        bool first = true;
        size_t sent = 0;
        for (const auto& p : trmodern::kParams) {
            if (!first) json += ",";
            first = false;
            json += "\"" + std::string(p.path) + "\":\"" + pseudo_value(p, rng) + "\"";
            sent++;
        }
        json += "}}";
        std::string r = http_post(host, port, "/api/model-values", json, "application/json");
        std::printf("Model values sent: %zu params, %zu bytes, resp %s\n",
                    sent, json.size(), r.substr(0, 100).c_str());
        std::fflush(stdout);
    }
    for (;;) {
        std::string body = "<soap:Envelope><soap:Header><cwmp:ID>" + serial +
            "</cwmp:ID></soap:Header><soap:Body><cwmp:Inform><DeviceId>"
            "<Manufacturer>libtrModern</Manufacturer><OUI>" + oui +
            "</OUI><ProductClass>ONT</ProductClass><SerialNumber>" + sn +
            "</SerialNumber></DeviceId></cwmp:Inform></soap:Body></soap:Envelope>";
        std::string resp = http_post(host, port, "/cwmp", body, "text/xml");
        auto msg = trmodern::parse(resp);
        if (msg) std::printf("Inform ok, codec rpc=%d id=%s\n",
                             static_cast<int>(msg->rpc), msg->id.c_str());
        else std::printf("Inform codec error\n");
        std::uniform_real_distribution<double> rssi_d(-26, -20), tx_d(2, 3), temp_d(45, 55);
        long uptime = std::chrono::duration_cast<std::chrono::seconds>(
            std::chrono::steady_clock::now() - start).count();
        char tel[512];
        std::snprintf(tel, sizeof(tel),
            "{\"device\":\"%s\",\"rssi_dbm\":%.1f,\"tx_dbm\":%.1f,\"temp_c\":%.1f,\"uptime_s\":%ld,\"fec_errors\":%u}",
            serial.c_str(), rssi_d(rng), tx_d(rng), temp_d(rng), uptime,
            static_cast<unsigned>(rng() % 1000));
        http_post(host, port, "/api/telemetry", tel, "application/json");
        std::printf("Telemetry %s\n", tel);
        std::this_thread::sleep_for(std::chrono::seconds(interval));
    }
}
