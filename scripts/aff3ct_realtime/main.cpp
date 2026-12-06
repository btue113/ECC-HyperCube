// Real-time behaviour of AFF3CT's 5G polar decoders, measured like examples/realtime.rs:
// every decode_siho call timed on its own, one frame at a time on one thread.
//
// Build against an AFF3CT v3.0.2 static library (see scripts/aff3ct_realtime/build.sh), then
//     cd <aff3ct checkout> && <this folder>/aff3ct_realtime [repeats] >> docs/wer/realtime.csv
// (no header line; run from the AFF3CT checkout, which holds the 5G frozen-bit table)
//
// For each point it decodes noisy frames near WER 1e-4 and then pure noise at the same LLR
// scale. "Undetected" counts wrong payloads whose CRC passed; "noise_accepted" counts noise
// frames whose output passed the CRC. Eb/N0 is per payload bit (rate k/n), as in the Rust
// example; the CRC-11 (11-5G) rides on top of the payload: K = k + 11.
#include <aff3ct.hpp>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <memory>
#include <random>
#include <string>
#include <vector>

using namespace aff3ct;
using API = tools::API_polar_dynamic_seq<int, float>;

struct TStats { double mean, p99, p999, max; };

static TStats stats(std::vector<double> us) {
	if (us.empty()) return {0, 0, 0, 0};
	std::sort(us.begin(), us.end());
	auto at = [&](double q) { return us[(size_t)std::llround((us.size() - 1) * q)]; };
	double sum = 0;
	for (double v : us) sum += v;
	return {sum / us.size(), at(0.99), at(0.999), at(1.0)};
}

static TStats min_of(const TStats& a, const TStats& b) {
	return {std::min(a.mean, b.mean), std::min(a.p99, b.p99), std::min(a.p999, b.p999), std::min(a.max, b.max)};
}

static void run(const std::string& label, int N, int k, double db, bool ascl, bool ga, long words, long noise_words,
                int repeats) {
	const int K = k + 11;
	const double sigma = std::sqrt(1.0 / (2.0 * ((double)k / N) * std::pow(10.0, db / 10.0)));
	std::unique_ptr<tools::Frozenbits_generator> fbg;
	tools::Sigma<> noise((float)sigma);  // the GA generator keeps a pointer to it: keep it alive
	if (ga) {
		fbg.reset(new tools::Frozenbits_generator_GA_Arikan(K, N));
		fbg->set_noise(noise);
	} else {
		fbg.reset(new tools::Frozenbits_generator_5G(K, N));
	}
	std::vector<bool> frozen(N);
	fbg->generate(frozen);

	module::CRC_polynomial<int> crc(k, "11-5G", 11);
	module::Encoder_polar_sys<int> enc(K, N, frozen);
	int idx_r0, idx_r1;
	auto patterns = tools::Nodes_parser<>::parse_ptr("{R0,R0L,R1,REP,REPL,SPC}", idx_r0, idx_r1);
	std::unique_ptr<module::Decoder_SIHO<int, float>> dec;
	if (ascl)
		dec.reset(new module::Decoder_polar_ASCL_fast_CA_sys<int, float, API>(K, N, 128, frozen, patterns, idx_r0,
		                                                                       idx_r1, crc, true));
	else
		dec.reset(new module::Decoder_polar_SCL_fast_CA_sys<int, float, API>(K, N, 8, frozen, patterns, idx_r0,
		                                                                      idx_r1, crc));

	std::vector<int> U(k), UK(K), X(N), V(K);
	std::vector<float> Y(N);
	TStats best_op{}, best_noise{};
	long errors = 0, undetected = 0, accepted = 0;
	for (int rep = 0; rep < repeats; rep++) {
		std::mt19937_64 rng(0x5eed0000ULL + N * 7 + k + (ascl ? 1 : 0));
		std::normal_distribution<double> gauss(0.0, 1.0);
		auto trial = [&](bool noise_only, bool& wrong, bool& passes) {
			for (int i = 0; i < k; i++) U[i] = (int)(rng() & 1);
			crc.build(U, UK);
			enc.encode(UK, X);
			const double scale = 2.0 / (sigma * sigma);
			for (int i = 0; i < N; i++) {
				const double s = noise_only ? 0.0 : (X[i] ? -1.0 : 1.0);  // BPSK: bit 0 -> +1
				Y[i] = (float)(scale * (s + sigma * gauss(rng)));            // positive favours 0
			}
			const auto t0 = std::chrono::steady_clock::now();
			dec->decode_siho(Y, V);
			const auto t1 = std::chrono::steady_clock::now();
			// the fast decoders mark a 1 by the sign bit (INT_MIN), not by the value 1
			for (int i = 0; i < K; i++) V[i] = V[i] != 0;
			wrong = !std::equal(U.begin(), U.end(), V.begin());
			passes = crc.check(V);
			return std::chrono::duration<double, std::micro>(t1 - t0).count();
		};
		bool w, p;
		for (int i = 0; i < 50; i++) trial(false, w, p);  // warm-up
		std::vector<double> us, noise_us;
		us.reserve(words);
		noise_us.reserve(noise_words);
		for (long i = 0; i < words; i++) {
			us.push_back(trial(false, w, p));
			if (rep == 0 && w) { errors++; undetected += p; }
		}
		for (long i = 0; i < noise_words; i++) {
			noise_us.push_back(trial(true, w, p));
			if (rep == 0) accepted += p;
		}
		const TStats op = stats(us), nz = stats(noise_us);
		best_op = rep ? min_of(best_op, op) : op;
		best_noise = rep ? min_of(best_noise, nz) : nz;
	}
	std::printf("\"%s\",%d,%d,%g,%ld,%.2f,%.2f,%.2f,%.2f,%ld,%ld,%ld,%.2f,%.2f,%.2f,%.2f,%ld\n", label.c_str(), N, k, db,
	            words, best_op.mean, best_op.p99, best_op.p999, best_op.max, errors, undetected, noise_words,
	            best_noise.mean, best_noise.p99, best_noise.p999, best_noise.max, accepted);
	std::fflush(stdout);
}

int main(int argc, char** argv) {
	// One point, no pure-noise blocks, for scripts/latency_tails.py:
	//     aff3ct_realtime point <N> <k> <ebn0> SCL|ASCL <ga 0|1> <words> [repeats]
	if (argc > 1 && std::string(argv[1]) == "point") {
		if (argc < 8) { std::fprintf(stderr, "usage: aff3ct_realtime point N k ebn0 SCL|ASCL ga words [repeats]\n"); return 2; }
		const bool ascl = std::string(argv[5]) == "ASCL";
		run(argv[5], std::atoi(argv[2]), std::atoi(argv[3]), std::atof(argv[4]), ascl, std::atoi(argv[6]) != 0,
		    std::atol(argv[7]), 0, argc > 8 ? std::atoi(argv[8]) : 3);
		return 0;
	}
	const int repeats = argc > 1 ? std::atoi(argv[1]) : 3;
	const double scale = std::getenv("REALTIME_SCALE") ? std::atof(std::getenv("REALTIME_SCALE")) : 1.0;
	auto w = [&](double x) { return std::max(1000L, (long)(x * scale)); };
	struct Point { int N, k; double db_scl8, db_ascl; bool ga; double words, noise; };
	// Eb/N0 near each decoder's own WER 1e-4 point (payload rate k/n)
	const Point points[] = {
		{128, 64, 4.1, 3.6, false, 200000, 5000},
		{256, 163, 3.8, 3.6, false, 100000, 3000},
		{512, 256, 2.8, 2.6, false, 100000, 2000},
		{1024, 513, 2.45, 2.3, false, 100000, 1000},
		{2048, 1025, 2.1, 2.05, true, 50000, 1000},
	};
	for (const auto& p : points) {
		const std::string tag = "(" + std::to_string(p.N) + ", " + std::to_string(p.k) + ")";
		run("Polar SCL8 + CRC-11 " + tag, p.N, p.k, p.db_scl8, false, p.ga, w(p.words), w(p.noise), repeats);
		run("Polar ASCL128 + CRC-11 " + tag, p.N, p.k, p.db_ascl, true, p.ga, w(p.words), w(p.noise), repeats);
	}
	return 0;
}
