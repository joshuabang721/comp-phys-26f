%%  Homework 10 Helper

%   GitHub: https://github.com/joshuabang721/comp-phys-26f

function matlab_hw10_helper(pathstr)

paths = string(jsondecode(fileread(pathstr)));

%%  Problem 1: PCA of noisy period-four Ising configurations

pidx = jsondecode(fileread(paths(1)));

C = jsondecode(fileread(paths(2 + 6*pidx)));

[U, L] = eig(C);
[l, lidx] = sort(diag(L), "descend")
Us = U(:, lidx)

writelines(jsonencode(l, PrettyPrint=true), paths(3 + 6*pidx));
writelines(jsonencode(Us, PrettyPrint=true), paths(4 + 6*pidx));

end