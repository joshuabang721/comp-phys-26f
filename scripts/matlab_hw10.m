%%  Homework 10

%   GitHub: https://github.com/joshuabang721/comp-phys-26f

function matlab_hw10(pathstr)

paths = string(jsondecode(fileread(pathstr)));

%%  Problem 1. PCA of noisy period-four Ising configurations

p08_eigval_la = jsondecode(fileread(paths(3)));
p08_eigvec_uia = jsondecode(fileread(paths(4)));
p08_letcord_z1n = jsondecode(fileread(paths(5)));
p08_letcord_z2n = jsondecode(fileread(paths(6)));
p08_retvar_f2 = jsondecode(fileread(paths(7)));
p30_letcord_z1n = jsondecode(fileread(paths(11)));
p30_letcord_z2n = jsondecode(fileread(paths(12)));
p30_retvar_f2 = jsondecode(fileread(paths(13)));
p50_letcord_z1n = jsondecode(fileread(paths(17)));
p50_letcord_z2n = jsondecode(fileread(paths(18)));
p50_retvar_f2 = jsondecode(fileread(paths(19)));

figure(1);
hold on;
grid on;
grid minor;
plot(p08_eigval_la);
title("Full Eigenvalue Spectrum (p = 0.08)");
xlabel("Eigenvalue Index α");
ylabel("Eigenvalue λ_α");
hold off;

disp("The two leading modes have a periodicity of four site indices. This reflects the original periodic configuration (++--++--...), which had a periodicity of 4 sites. The two leading modes dominate because the original periodic configuration, along with its four possible shifts, have a parity of two, and they can all be represented with two independent modes.");

figure(2);
hold on;
grid on;
grid minor;
plot(p08_eigvec_uia(:,1));
plot(p08_eigvec_uia(:,2));
title("Two Leading Eigenvectors (p = 0.08)");
xlabel("Site Index i");
ylabel("Eigenvector u_αi");
legend("First Eigenvector (α = 1)", "Second Eigenvector (α = 2)");
hold off;

figure(3);
hold on;
grid on;
grid minor;
plot(p08_letcord_z1n, p08_letcord_z2n, 'o');
title("Latent Coordinates (PCA, p = 0.08, f = " + p08_retvar_f2 + ")");
xlabel("Z1");
ylabel("Z2");
hold off;

figure(4);
hold on;
grid on;
grid minor;
plot(p30_letcord_z1n, p30_letcord_z2n, 'o');
title("Latent Coordinates (PCA, p = 0.30, f = " + p30_retvar_f2 + ")");
xlabel("Z1");
ylabel("Z2");
hold off;

figure(5);
hold on;
grid on;
grid minor;
plot(p50_letcord_z1n, p50_letcord_z2n, 'o');
title("Latent Coordinates (PCA, p = 0.50, f = " + p50_retvar_f2 + ")");
xlabel("Z1");
ylabel("Z2");
hold off;

disp("The four translated patterns is indicative of the original periodic configuration (++--++--...), which similarly had four-fold periodicity. As a bigger fraction of the original configuration is flipped, more of that periodic structure is lost to random noise, so the four-fold symmetry is weakened.");

%%  Problem 2. Train a linear autoencoder on the same data

s0orig = jsondecode(fileread(paths(22)));
s1orig = jsondecode(fileread(paths(23)));
s0rec = jsondecode(fileread(paths(24)));
s1rec = jsondecode(fileread(paths(25)));
z1 = jsondecode(fileread(paths(26)));
z2 = jsondecode(fileread(paths(27)));
loss = jsondecode(fileread(paths(28)));

lossPCA = 0.5 * sum(p08_eigval_la(3:end));

figure(6);
hold on;
grid on;
grid minor;
plot(loss);
yline(lossPCA);
title("Reconstruction Loss");
xlabel("Iteration k");
ylabel("Loss L");
legend("AE Loss", "PCA Loss Lower Bound");
hold off;

disp("L(k = 0) = " + loss(1));
disp("L(k = 100) = " + loss(101));
disp("L(k = 300) = " + loss(301));
disp("L(k = 600) = " + loss(601));
disp("The value of the AE loss seems to approach a plateau. The smallest error of the AE loss versus the PCA loss is " + min(abs((loss - lossPCA) / lossPCA)) + ".");

figure(7);
hold on;
grid on;
grid minor;
plot(s0orig);
plot(s0rec);
title("Noisy Spin Configuration 0");
xlabel("Lattice Index i");
ylabel("Spin");
legend("Original Configuration", "Autoencoder Reconstruction");
hold off;

figure(8);
hold on;
grid on;
grid minor;
plot(s1orig);
plot(s1rec);
title("Noisy Spin Configuration 1");
xlabel("Lattice Index i");
ylabel("Spin");
legend("Original Configuration", "Autoencoder Reconstruction");
hold off;

disp("The autoencoder captures the general or dominant behavior of the spin configurations, so small fluctuations such as isolated flips are ignored and discarded entirely. Since the AE is a linear transform with general real-valued parameters We and Wd (ie there is no activation function that discretizes the calculation) the reconstructed values are free to take any real value, although they tend to choose values that are close to +-1.");

figure(9);
hold on;
grid on;
grid minor;
plot(z1, z2, 'o');
title("Latent Coordinates (AE)");
xlabel("Z1");
ylabel("Z2");
hold off;

disp("The AE latent scatter (z2 vs z1) has different axes compared to the PCA latent scatter, even though they describe the same 2D subspace. This is because the two methods use different coordinate systems (different specific eigenvalues) to describe the subspace. It is possible to describe a space with two entirely different coordinate systems, and this is demonstrated by how the overarching patterns of the subspace (the 4-fold rotational symmetry) can be seen in both representations.");

end