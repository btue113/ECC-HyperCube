// 5G NR LDPC baseline: AFF3CT v3.0.2's layered BP decoders on the rate-matched 5G NR codes
// written by scripts/nr_ldpc.py, one frame at a time, measured like examples/realtime.rs.
//
//   aff3ct_ldpc wer   <alist> <punct> <k> <dec> <dbs> [max_words] [max_errs] [threads]
//   aff3ct_ldpc point <alist> <punct> <k> <dec> <db> <words> [noise_words] [repeats]
//
// <k> is the code dimension, or <K>/<payload> when a CRC of K - payload bits rides inside the
// code (Eb/N0 is then per payload bit, and the label says CRC-<K - payload>; the CRC bits are not
// simulated: a CRC of c bits passes a wrong codeword with probability about 2^-c).
// <dec> is spa:<iters> (sum-product) or nms:<factor>:<iters> (normalized min-sum), both on
// AFF3CT's horizontal layered schedule with syndrome early stop.
//
// The all-zero codeword is sent (exact for these decoders: BPSK/AWGN and BP are symmetric),
// BPSK with Eb/N0 per payload bit (rate k/n, n = transmitted bits). Punctured columns get LLR 0.
// A frame is wrong if any decoded codeword bit is 1; "undetected" counts wrong frames whose
// output satisfies every check (a valid, wrong codeword).
//
// wer:   one CSV row per Eb/N0, every thread on its own decoder, until max_errs word errors
//        (default 100) or max_words words (default 1,000,000):
//        decoder,n,k,ebn0,words,errors,undetected,wer
// point: one thread, every decode timed on its own, smallest of `repeats` runs over the same
//        frames, then pure noise at the same LLR scale (the worst case: no early stop):
//        decoder,n,k,ebn0,words,mean_us,p99_us,p999_us,max_us,errors,undetected,
//        noise_words,noise_mean_us,noise_p99_us,noise_p999_us,noise_max_us,noise_accepted
#include <aff3ct.hpp>

#include <algorithm>
#include <atomic>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <fstream>
#include <memory>
#include <random>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

using namespace aff3ct;
using Dec = module::Decoder_SIHO<int, float>;

struct Code {
	tools::Sparse_matrix H;  // rows = variable nodes (N), cols = checks (AFF3CT's convention)
	std::vector<bool> punct;
	std::vector<unsigned> info;
	int N, n, k;
	int payload;  // bits the Eb/N0 is counted on: k, or k minus a CRC carried inside the code
};

static Code load(const std::string& alist, const std::string& punct_file, const std::string& k_arg) {
	Code c;
	// "<k>", or "<k>/<payload>" when a CRC of k - payload bits rides inside the code
	const auto slash = k_arg.find('/');
	const int k = std::stoi(k_arg.substr(0, slash));
	c.payload = slash == std::string::npos ? k : std::stoi(k_arg.substr(slash + 1));
	std::ifstream f(alist);
	c.H = tools::AList::read(f);
	c.N = (int)c.H.get_n_rows();
	c.punct.assign(c.N, false);
	std::ifstream p(punct_file);
	int idx, np = 0;
	while (p >> idx) {
		c.punct[idx] = true;
		np++;
	}
	c.n = c.N - np;
	c.k = k;
	for (int i = 0; i < k; i++) c.info.push_back(i);
	return c;
}

static std::unique_ptr<Dec> make_decoder(const Code& c, const std::string& spec) {
	std::vector<std::string> f;
	std::stringstream ss(spec);
	for (std::string t; std::getline(ss, t, ':');) f.push_back(t);
	if (f[0] == "spa" && f.size() == 2) {
		tools::Update_rule_SPA<float> rule((unsigned)c.H.get_cols_max_degree());
		return std::unique_ptr<Dec>(new module::Decoder_LDPC_BP_horizontal_layered<int, float, tools::Update_rule_SPA<float>>(
		    c.k, c.N, std::stoi(f[1]), c.H, c.info, rule, true, 1));
	}
	if (f[0] == "nms" && f.size() == 3) {
		tools::Update_rule_NMS<float> rule(std::stof(f[1]));
		return std::unique_ptr<Dec>(new module::Decoder_LDPC_BP_horizontal_layered<int, float, tools::Update_rule_NMS<float>>(
		    c.k, c.N, std::stoi(f[2]), c.H, c.info, rule, true, 1));
	}
	std::fprintf(stderr, "decoder must be spa:<iters> or nms:<factor>:<iters>\n");
	std::exit(2);
}

static bool satisfies_checks(const Code& c, const std::vector<int>& cw) {
	const auto& Ht = c.H;  // checks are columns: walk variable rows and accumulate parities
	std::vector<uint8_t> par(Ht.get_n_cols(), 0);
	for (int v = 0; v < c.N; v++)
		if (cw[v])
			for (auto chk : Ht.get_cols_from_row(v)) par[chk] ^= 1;
	for (auto b : par)
		if (b) return false;
	return true;
}

static double sigma_of(const Code& c, double db) {
	return std::sqrt(1.0 / (2.0 * ((double)c.payload / c.n) * std::pow(10.0, db / 10.0)));
}

static void fill(const Code& c, double sigma, bool noise_only, std::mt19937_64& rng, std::vector<float>& L) {
	std::normal_distribution<double> g(0.0, 1.0);
	const double scale = 2.0 / (sigma * sigma);
	for (int v = 0; v < c.N; v++)
		L[v] = c.punct[v] ? 0.f : (float)(scale * ((noise_only ? 0.0 : 1.0) + sigma * g(rng)));
}

// decode one frame into `cw` (all N hard decisions; `flag` is AFF3CT's one-element convergence
// flag): (wrong, valid codeword)
static void decode(Dec& d, const Code& c, const std::vector<float>& L, std::vector<int8_t>& flag, std::vector<int>& cw,
                   bool& wrong, bool& valid) {
	d.decode_siho_cw(L.data(), flag.data(), cw.data());
	wrong = std::any_of(cw.begin(), cw.end(), [](int b) { return b != 0; });
	valid = satisfies_checks(c, cw);
}

static std::string label(const Code& c, const std::string& spec) {
	char buf[160];
	if (c.payload == c.k)
		std::snprintf(buf, sizeof buf, "5G NR LDPC %s (%d, %d)", spec.c_str(), c.n, c.k);
	else
		std::snprintf(buf, sizeof buf, "5G NR LDPC %s (%d, %d) + CRC-%d", spec.c_str(), c.n, c.payload, c.k - c.payload);
	return buf;
}

static int wer(const Code& c, const std::string& spec, const std::vector<double>& dbs, long max_words, long max_errs,
               int threads) {
	std::printf("decoder,n,k,ebn0,words,errors,undetected,wer\n");
	for (double db : dbs) {
		const double sigma = sigma_of(c, db);
		std::atomic<long> words(0), errors(0), undetected(0);
		std::vector<std::thread> pool;
		for (int t = 0; t < threads; t++)
			pool.emplace_back([&, t] {
				auto d = make_decoder(c, spec);
				std::mt19937_64 rng(0x1d9c0000ULL + (uint64_t)c.n * 131 + (uint64_t)(db * 1000) * 7 + t);
				std::vector<float> L(c.N);
				std::vector<int8_t> flag(1);
				std::vector<int> cw(c.N);
				while (errors.load() < max_errs && words.fetch_add(1) < max_words) {
					fill(c, sigma, false, rng, L);
					bool wrong, valid;
					decode(*d, c, L, flag, cw, wrong, valid);
					if (wrong) {
						errors++;
						if (valid) undetected++;
					}
				}
			});
		for (auto& th : pool) th.join();
		long w = std::min(words.load(), max_words);
		std::printf("\"%s\",%d,%d,%g,%ld,%ld,%ld,%.3e\n", label(c, spec).c_str(), c.n, c.payload, db, w,
		            errors.load(), undetected.load(), (double)errors.load() / w);
		std::fflush(stdout);
	}
	return 0;
}

struct TStats { double mean, p99, p999, max; };

static TStats stats(std::vector<double> us) {
	std::sort(us.begin(), us.end());
	auto at = [&](double q) { return us[(size_t)std::llround((us.size() - 1) * q)]; };
	double s = 0;
	for (double x : us) s += x;
	return {s / us.size(), at(0.99), at(0.999), at(1.0)};
}

static int point(const Code& c, const std::string& spec, double db, long words, long noise_words, int repeats) {
	const double sigma = sigma_of(c, db);
	auto d = make_decoder(c, spec);
	std::vector<std::vector<float>> frames(words), noise(noise_words);
	std::mt19937_64 rng(0x7e5700ULL + (uint64_t)c.n * 31 + c.k);
	for (auto& f : frames) {
		f.resize(c.N);
		fill(c, sigma, false, rng, f);
	}
	for (auto& f : noise) {
		f.resize(c.N);
		fill(c, sigma, true, rng, f);
	}
	std::vector<int8_t> flag(1);
	std::vector<int> cw(c.N);
	// errs: wrong frames; undet: wrong frames with a valid output; valid: frames with a valid output
	auto timed = [&](const std::vector<std::vector<float>>& set, long& errs, long& undet, long& valids) {
		std::vector<double> us(set.size());
		errs = undet = valids = 0;
		for (size_t i = 0; i < set.size(); i++) {
			auto t0 = std::chrono::steady_clock::now();
			d->decode_siho_cw(set[i].data(), flag.data(), cw.data());
			auto t1 = std::chrono::steady_clock::now();
			us[i] = std::chrono::duration<double, std::micro>(t1 - t0).count();
			bool wrong = std::any_of(cw.begin(), cw.end(), [](int b) { return b != 0; });
			bool valid = satisfies_checks(c, cw);
			errs += wrong;
			undet += wrong && valid;
			valids += valid;
		}
		return stats(us);
	};
	TStats op{1e30, 1e30, 1e30, 1e30}, nz{1e30, 1e30, 1e30, 1e30};
	long errors = 0, undetected = 0, valid_ops = 0, n_err = 0, n_undet = 0, accepted = 0;
	for (int r = 0; r < repeats; r++) {
		auto a = timed(frames, errors, undetected, valid_ops);
		auto b = timed(noise, n_err, n_undet, accepted);  // noise: any valid output is accepted noise
		op = {std::min(op.mean, a.mean), std::min(op.p99, a.p99), std::min(op.p999, a.p999), std::min(op.max, a.max)};
		nz = {std::min(nz.mean, b.mean), std::min(nz.p99, b.p99), std::min(nz.p999, b.p999), std::min(nz.max, b.max)};
	}
	std::printf("\"%s\",%d,%d,%g,%ld,%.2f,%.2f,%.2f,%.2f,%ld,%ld,%ld,%.2f,%.2f,%.2f,%.2f,%ld\n",
	            label(c, spec).c_str(), c.n, c.payload, db, words, op.mean, op.p99, op.p999, op.max, errors, undetected,
	            noise_words, nz.mean, nz.p99, nz.p999, nz.max, accepted);
	return 0;
}

int main(int argc, char** argv) {
	if (argc < 7) {
		std::fprintf(stderr, "see the comment at the top of scripts/aff3ct_ldpc/main.cpp\n");
		return 2;
	}
	std::string mode = argv[1];
	Code c = load(argv[2], argv[3], argv[4]);
	std::string spec = argv[5];
	if (mode == "wer") {
		std::vector<double> dbs;
		std::stringstream ss(argv[6]);
		for (std::string t; std::getline(ss, t, ',');) dbs.push_back(std::stod(t));
		long max_words = argc > 7 ? std::atol(argv[7]) : 1000000;
		long max_errs = argc > 8 ? std::atol(argv[8]) : 100;
		int threads = argc > 9 ? std::atoi(argv[9]) : (int)std::min(8u, std::thread::hardware_concurrency());
		return wer(c, spec, dbs, max_words, max_errs, threads);
	}
	if (mode == "point" && argc >= 8) {
		long noise_words = argc > 8 ? std::atol(argv[8]) : 2000;
		int repeats = argc > 9 ? std::atoi(argv[9]) : 3;
		return point(c, spec, std::stod(argv[6]), std::atol(argv[7]), noise_words, repeats);
	}
	std::fprintf(stderr, "unknown mode %s\n", mode.c_str());
	return 2;
}
