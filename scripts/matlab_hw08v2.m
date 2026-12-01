%%  Homework 08

%   GitHub: https://github.com/joshuabang721/comp-phys-26f

function matlab_hw08v2(pathstr)

paths = string(jsondecode(fileread(pathstr)));

%%  Problem 1. Lax method for the advection equation

v = 1.0;
dx = 0.1;

x = jsondecode(fileread(paths(01)));

t1 = jsondecode(fileread(paths(02)));
u10 = jsondecode(fileread(paths(03)));
u11 = jsondecode(fileread(paths(04)));
u12 = jsondecode(fileread(paths(05)));
u13 = jsondecode(fileread(paths(06)));
u14 = jsondecode(fileread(paths(07)));
e1 = jsondecode(fileread(paths(08)));

figure(1);
hold on;
plot(x, u10);
plot(x, u11);
plot(x, u12);
plot(x, u13);
plot(x, u14);
title("Wave Propagation (dt = 0.06)");
xlabel("Position");
ylabel("Distribution");
legend("t = 0", "t = 5", "t = 10", "t = 15", "t = 20");
hold off;

t2 = jsondecode(fileread(paths(09)));
u20 = jsondecode(fileread(paths(10)));
u21 = jsondecode(fileread(paths(11)));
u22 = jsondecode(fileread(paths(12)));
u23 = jsondecode(fileread(paths(13)));
u24 = jsondecode(fileread(paths(14)));
e2 = jsondecode(fileread(paths(15)));

figure(2);
hold on;
plot(x, u20);
plot(x, u21);
plot(x, u22);
plot(x, u23);
plot(x, u24);
title("Wave Propagation (dt = 0.10)");
xlabel("Position");
ylabel("Distribution");
legend("t = 0", "t = 5", "t = 10", "t = 15", "t = 20");
hold off;

t3 = jsondecode(fileread(paths(16)));
u30 = jsondecode(fileread(paths(17)));
u31 = jsondecode(fileread(paths(18)));
u32 = jsondecode(fileread(paths(19)));
u33 = jsondecode(fileread(paths(20)));
u34 = jsondecode(fileread(paths(21)));
e3 = jsondecode(fileread(paths(22)));

figure(3);
hold on;
plot(x, u30);
plot(x, u31);
plot(x, u32);
plot(x, u33);
plot(x, u34);
title("Wave Propagation (dt = 0.14)");
xlabel("Position");
ylabel("Distribution");
legend("t = 0", "t = 5", "t = 10", "t = 15", "t = 20");
hold off;

figure(4);
hold on;
plot(t1, e1 / e1(1));
plot(t2, e2 / e2(1));
title("Conservation of Energy");
xlabel("Time");
ylabel("Energy");
legend("dt = 0.06, C = " + v * 0.06 / dx, "dt = 0.10, C = " + v * 0.10 / dx);
hold off;

figure(5);
hold on;
plot(t3, e3 / e3(1));
title("Conservation of Energy");
xlabel("Time");
ylabel("Energy");
legend("dt = 0.14, C = " + v * 0.14 / dx);
hold off;

disp("The behavior of the system depends heavily on the size of the time step. For the first system (C = 0.6 < 1.0), the waveform decayed and spreaded in a way that loses energy over time. For the second system (C = 1.0), the waveform had the same shape and energy for the entire time and underwent pure translation. For the third system (C = 1.4 > 1.0), the waveform grew uncontrollably and the energy shot to infinity.");
disp("In general, C < 1.0 means forward propagation, diffusion in shape, loss of energy, and numerical stability. C = 1.0 means forward propagation, conservation of shape and energy, and numerical stability. C > 1.0 means no propagation, severe warping of shape, uncontrollable growth in energy, and numerical instability.");


%%  Problem 2. Crank–Nicolson method for the diffusion equation

x = jsondecode(fileread(paths(23)));
t = jsondecode(fileread(paths(24)));
diff00 = jsondecode(fileread(paths(25)));
diff15 = jsondecode(fileread(paths(26)));
diff30 = jsondecode(fileread(paths(27)));
diff45 = jsondecode(fileread(paths(28)));
diff60 = jsondecode(fileread(paths(29)));
peaksim = jsondecode(fileread(paths(30)));
peakext = jsondecode(fileread(paths(31)));

figure(6);
hold on;
plot(x, diff00);
plot(x, diff15);
plot(x, diff30);
plot(x, diff45);
plot(x, diff60);
title("Diffusion");
xlabel("Position");
ylabel("Distribution");
legend("t = 0", "t = 15", "t = 30", "t = 45", "t = 60");
hold off;

figure(7);
hold on;
plot(t, peakext);
plot(t, peaksim);
title("Peak Concentration (x = 0)");
xlabel("Time");
ylabel("Concentration");
legend("Analytic", "Simulated");
hold off;

%%  Nonlinear Korteweg–de Vries equation and soliton trains

x = jsondecode(fileread(paths(32)));
t = jsondecode(fileread(paths(33)));
wave0 = jsondecode(fileread(paths(34)));
wave1 = jsondecode(fileread(paths(35)));
wave3 = jsondecode(fileread(paths(36)));
wavesurface = jsondecode(fileread(paths(37)));

figure(8);
hold on;
plot(x, wave0);
plot(x, wave1);
plot(x, wave3);
title("Wave Propagation (dt = 0.0001)");
xlabel("Position");
ylabel("Wave");
legend("t = 0", "t = t_B", "t = 3*t_B");
hold off;

disp("The wave seems to flatten towards the left, with some localized peaks at around x = 0.4. At t = 3*tB, there are around 6 or 7 prominent wave crests.");

figure(9);
hold on;
surf(x, t, wavesurface);
title("Wave Propagation");
xlabel("Position");
ylabel("Time");
zlabel("Wave");
view(45, 60);
colormap(jet);
colorbar;
shading interp;
contour3(x, t, wavesurface, 'k');
hold off;

disp("Seemingly, the two smooth raised portions of the initial cosine curve fold into three or four prominent peaks that travel toward each other. When the two middle peaks meet in the middle, the tall peak on the left seems to absorb the shorter peaks on the right. Eventually, there are a few very prominent crests moving roughly parallel to each other, but if the simulation were to continue then the tall crest in the middle would absorb the others.");

wave3 = jsondecode(fileread(paths(38)));

figure(10);
hold on;
plot(x, wave3);
title("Wave Propagation (dt = 0.00005)");
xlabel("Position");
ylabel("Wave");
legend("t = 3*t_B");
hold off;

disp("The finer time resolution seems to have made the waves more stable and more resilient to self-interaction or perturbation.");


end