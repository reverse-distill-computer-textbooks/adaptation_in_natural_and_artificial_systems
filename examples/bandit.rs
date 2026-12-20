// Exact horizon-three Bayes planning for a two-regime toy bandit.
type Q = [[u32; 2]; 2];
fn solve(q: Q, w: [u32; 2], h: u32) -> u32 {
    if h == 0 { return 0; }
    q.into_iter().map(|p| {
        let yes = [w[0]*p[0], w[1]*p[1]];
        let no = [w[0]*(4-p[0]), w[1]*(4-p[1])];
        (yes[0]+yes[1])*4u32.pow(h-1) + solve(q,yes,h-1) + solve(q,no,h-1)
    }).max().unwrap()
}
fn oracle(q: Q, w: [u32; 2], h: u32) -> u32 {
    (0..1u32<<((1u32<<h)-1)).map(|tree| {
        let mut total = 0;
        for (regime, mass) in w.into_iter().enumerate() {
            for path in 0..1u32<<h {
                let (mut node, mut likelihood) = (0, mass);
                for t in 0..h {
                    let bit = (path>>t)&1;
                    let p = q[((tree>>node)&1) as usize][regime];
                    likelihood *= if bit == 1 { p } else { 4-p };
                    node = 2*node+1+bit;
                }
                total += path.count_ones()*likelihood;
            }
        }
        total
    }).max().unwrap()
}
fn main() {
    let mut checks = 0;
    for a in 0..5 { for b in 0..5 { for c in 0..5 { for d in 0..5 {
        let q = [[a,b],[c,d]];
        for w in [[1,1],[1,3],[3,1]] { for h in 0..=3 {
            assert_eq!(solve(q,w,h),oracle(q,w,h),"{q:?} {w:?} {h}");
            checks += 1;
        }}
    }}}}
    println!("bandit checks={checks} example={}/128",solve([[1,3],[2,2]],[1,1],3));
}
