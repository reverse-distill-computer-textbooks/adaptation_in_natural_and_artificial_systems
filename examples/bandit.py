"""Exact horizon-three Bayes planning for a two-regime toy bandit."""
from itertools import product

def posterior_weights(q, w, success):
    return tuple(m * (p if success else 4-p) for m, p in zip(w, q))

def solve(q, w, h):
    if not h:
        return 0
    def score(a):
        yes = posterior_weights(a, w, True)
        no = posterior_weights(a, w, False)
        return sum(yes) * 4**(h-1) + solve(q, yes, h-1) + solve(q, no, h-1)
    return max(map(score, q))

def oracle(q, w, h):
    def tree_value(tree):
        total = 0
        for regime, mass in enumerate(w):
            for outcomes in product((0, 1), repeat=h):
                node, likelihood = 0, mass
                for bit in outcomes:
                    p = q[(tree >> node) & 1][regime]
                    likelihood *= p if bit else 4-p
                    node = 2*node+1+bit
                total += sum(outcomes)*likelihood
        return total
    return max(map(tree_value, range(1 << ((1 << h)-1))))

if __name__ == "__main__":
    checks = 0
    for a,b,c,d in product(range(5), repeat=4):
        for w in ((1,1),(1,3),(3,1)):
            q = ((a,b),(c,d))
            for h in range(4):
                assert solve(q,w,h) == oracle(q,w,h), (q,w,h)
                checks += 1
    q, w, h = ((1,3),(2,2)), (1,1), 3
    print(f"bandit checks={checks} example={solve(q,w,h)}/{sum(w)*4**h}")
