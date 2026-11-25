=== FUN_1400191e0 1400191e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400191e0(longlong param_1,int *param_2,longlong param_3)

{
  int iVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  double dVar4;
  double dVar5;
  double dVar6;
  double dVar7;
  float fVar8;
  undefined1 auStack_a8 [32];
  undefined8 local_88;
  undefined1 local_78 [16];
  float local_68;
  float local_64;
  float local_60;
  float local_5c;
  ulonglong local_58;
  
  dVar4 = DAT_140398678;
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  if (((**(char **)(*(longlong *)(param_1 + 8) + 0x128) != '\0') &&
      (*(char *)(*(longlong *)(param_1 + 8) + 0x30) == '\0')) ||
     ((*(int *)(param_3 + 0x28) != 3 && (*(int *)(param_3 + 0x28) != 4)))) {
    dVar5 = (double)(*(int *)(param_3 + 0x4c) - param_2[0xc]) / (double)param_2[0xe];
    dVar5 = (double)FUN_1402a8ee4((double)param_2[3] * (DAT_140398678 - dVar5) +
                                  (double)param_2[1] * dVar5);
    dVar6 = (double)((float)(*(int *)(param_3 + 0x3c) + *(int *)(param_3 + 0x38)) * DAT_1403985ec);
    dVar6 = (double)FUN_1402a8ee4((dVar4 - dVar6) * (double)*param_2 + (double)param_2[2] * dVar6);
    dVar7 = (double)((float)*(int *)(param_3 + 0x38) * DAT_1403985ec);
    fVar8 = (float)(int)dVar6 - DAT_140398620;
    dVar4 = (double)FUN_1402a8ee4((dVar4 - dVar7) * (double)*param_2 + (double)param_2[2] * dVar7);
    iVar1 = *(int *)(param_3 + 0x28);
    local_5c = (float)(int)dVar5 + DAT_140398690;
    local_64 = (float)(int)dVar5 - DAT_140398690;
    local_68 = (float)(int)dVar4 + DAT_140398620;
    local_60 = fVar8;
    if (iVar1 == 4) {
      FUN_1400189a0(param_1,param_2,param_3);
    }
    else {
      if (((*(int *)(param_3 + 0x24) == 8) || (*(int *)(param_3 + 0x24) == 9)) &&
         ((iVar1 == 2 || (iVar1 == 5)))) {
        uVar2 = *(undefined8 *)(param_1 + 0x28);
        uVar3 = *(undefined8 *)(param_1 + 0x1c0);
        FUN_140105030(local_78,&local_68);
        FUN_14010696c(uVar2,local_78,uVar3);
      }
      uVar2 = *(undefined8 *)(param_1 + 0x28);
      uVar3 = *(undefined8 *)(param_1 + 0xd8);
      FUN_140105030(local_78,&local_68);
      local_88 = 0;
      FUN_14010678c(uVar2,local_78,uVar3,DAT_140398620);
    }
  }
  return;
}


=== FUN_140019440 140019440

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140019440(longlong param_1,int *param_2,longlong *param_3,longlong *param_4,float param_5)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  longlong lVar7;
  float fVar8;
  float fVar9;
  longlong *plVar10;
  double dVar11;
  double dVar12;
  double dVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  undefined1 auStack_108 [32];
  undefined8 local_e8;
  undefined1 local_d8 [16];
  longlong *local_c8;
  longlong *local_c0;
  float local_b8;
  float local_b4;
  float local_b0;
  float local_ac;
  ulonglong local_a8;
  
  dVar11 = DAT_140398678;
  fVar8 = DAT_14039860c;
  local_a8 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  local_c8 = param_3;
  local_c0 = param_4;
  if (((**(char **)(*(longlong *)(param_1 + 8) + 0x128) == '\0') ||
      (*(char *)(*(longlong *)(param_1 + 8) + 0x30) != '\0')) && (*param_4 == 0)) {
    iVar3 = *(int *)(*param_3 + 0x28);
    if (((iVar3 - 2U < 2) || ((iVar3 == 1 && (*(int *)(*param_3 + 0x44) == 0)))) || (iVar3 == 5)) {
      plVar10 = (longlong *)param_3[1];
      goto LAB_14001987e;
    }
  }
  lVar7 = *param_4;
  lVar4 = *param_3;
  if (lVar7 == 0) {
    fVar16 = (float)*(int *)(lVar4 + 0x3c);
    fVar15 = (float)*(int *)(lVar4 + 0x38) + fVar16 * DAT_14039860c;
    dVar12 = (double)(*(int *)(lVar4 + 0x4c) - param_2[0xc]) / (double)param_2[0xe];
    dVar12 = (double)FUN_1402a8ee4((DAT_140398678 - dVar12) * (double)param_2[3] +
                                   (double)param_2[1] * dVar12);
  }
  else {
    dVar13 = (double)param_5;
    dVar12 = DAT_140398678 - dVar13;
    fVar15 = (float)((double)((float)*(int *)(lVar4 + 0x38) +
                             (float)*(int *)(lVar4 + 0x3c) * DAT_14039860c) * dVar12 +
                    (double)((float)*(int *)(lVar7 + 0x38) +
                            (float)*(int *)(lVar7 + 0x3c) * DAT_14039860c) * dVar13);
    fVar16 = (float)((double)*(int *)(lVar4 + 0x3c) * dVar12 +
                    (double)*(int *)(lVar7 + 0x3c) * dVar13);
    dVar12 = (double)(((float)((double)*(int *)(lVar4 + 0x4c) * dVar12 +
                              (double)*(int *)(lVar7 + 0x4c) * dVar13) - (float)param_2[0xc]) /
                     (float)param_2[0xe]);
    dVar12 = (double)param_2[3] * (DAT_140398678 - dVar12) + (double)param_2[1] * dVar12;
  }
  dVar13 = (double)((fVar16 * fVar8 + fVar15) * DAT_1403985ec);
  dVar13 = (double)FUN_1402a8ee4((dVar11 - dVar13) * (double)*param_2 + (double)param_2[2] * dVar13)
  ;
  fVar9 = DAT_140398620;
  fVar14 = (float)(int)dVar13 - DAT_140398620;
  dVar13 = (double)((fVar15 - fVar16 * fVar8) * DAT_1403985ec);
  dVar11 = (double)FUN_1402a8ee4((dVar11 - dVar13) * (double)*param_2 + (double)param_2[2] * dVar13)
  ;
  local_b8 = (float)(int)dVar11 + fVar9;
  local_b4 = (float)(int)dVar12 - DAT_140398690;
  local_ac = (float)(int)dVar12 + DAT_140398690;
  local_b0 = fVar14;
  if (*param_4 == 0) {
    if ((*(int *)(*param_3 + 0x28) == 1) && (0 < *(int *)(*param_3 + 0x44))) {
      uVar5 = *(undefined8 *)(param_1 + 0x28);
      uVar6 = *(undefined8 *)(param_1 + 0x1c8);
      FUN_140105030(local_d8,&local_b8);
      FUN_14010696c(uVar5,local_d8,uVar6);
      uVar5 = *(undefined8 *)(param_1 + 0x28);
      uVar6 = *(undefined8 *)(param_1 + 0x1d8);
      FUN_140105030(local_d8,&local_b8);
      local_e8 = 0;
      FUN_14010678c(uVar5,local_d8,uVar6,fVar9);
      local_b4 = local_b4 + DAT_14039880c;
      local_b8 = local_b8 + DAT_14039880c;
      local_b0 = local_b0 + fVar9;
      local_ac = local_ac + fVar9;
      uVar5 = *(undefined8 *)(param_1 + 0x28);
      uVar6 = *(undefined8 *)(param_1 + 0xd8);
      FUN_140105030(local_d8,&local_b8);
      local_e8 = 0;
      FUN_14010678c(uVar5,local_d8,uVar6,fVar9);
    }
    uVar5 = *(undefined8 *)(param_1 + 0x28);
    uVar6 = *(undefined8 *)(param_1 + 0xd8);
    FUN_140105030(local_d8,&local_b8);
    local_e8 = 0;
    FUN_14010678c(uVar5,local_d8,uVar6,fVar9);
  }
  else {
    uVar5 = *(undefined8 *)(param_1 + 0x28);
    uVar6 = *(undefined8 *)(param_1 + 0x1c8);
    FUN_140105030(local_d8,&local_b8);
    FUN_14010696c(uVar5,local_d8,uVar6);
  }
  plVar10 = (longlong *)param_3[1];
LAB_14001987e:
  if (plVar10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar10 + 1;
    lVar7 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plVar10)(plVar10);
      LOCK();
      piVar2 = (int *)((longlong)plVar10 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar10 + 8))(plVar10);
      }
    }
  }
  plVar10 = (longlong *)param_4[1];
  if (plVar10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar10 + 1;
    lVar7 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plVar10)(plVar10);
      LOCK();
      piVar2 = (int *)((longlong)plVar10 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar10 + 8))(plVar10);
      }
    }
  }
  return;
}


=== FUN_140019920 140019920

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140019920(longlong param_1,longlong param_2,longlong param_3)

{
  undefined8 uVar1;
  undefined8 uVar2;
  float fVar3;
  double dVar4;
  double dVar5;
  double dVar6;
  double dVar7;
  float fVar8;
  undefined1 auStack_b8 [32];
  undefined8 local_98;
  undefined1 local_88 [16];
  float local_78;
  float local_74;
  float local_70;
  float local_6c;
  ulonglong local_68;
  
  dVar4 = DAT_140398678;
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  dVar5 = (double)(*(int *)(param_3 + 0x4c) - *(int *)(param_2 + 0x30)) /
          (double)*(int *)(param_2 + 0x38);
  dVar5 = (double)FUN_1402a8ee4((double)*(int *)(param_2 + 0xc) * (DAT_140398678 - dVar5) +
                                (double)*(int *)(param_2 + 4) * dVar5);
  dVar6 = (double)((float)*(int *)(param_3 + 0x40) / DAT_1403987f0);
  dVar6 = (double)FUN_1402a8ee4((dVar4 - dVar6) * (double)*(int *)(param_2 + 0x28) +
                                (double)*(int *)(param_2 + 0x20) * dVar6);
  fVar3 = DAT_140398728;
  dVar7 = (double)((float)*(int *)(param_3 + 0x40) / DAT_1403987f0);
  fVar8 = (float)(int)dVar6 + DAT_140398728;
  dVar4 = (double)FUN_1402a8ee4((double)*(int *)(param_2 + 0x28) * (dVar4 - dVar7) +
                                (double)*(int *)(param_2 + 0x20) * dVar7);
  uVar1 = *(undefined8 *)(param_1 + 0x28);
  uVar2 = *(undefined8 *)(param_1 + 0xd8);
  local_74 = (float)(int)dVar5 - fVar3;
  local_6c = (float)(int)dVar5 + fVar3;
  local_78 = (float)(int)dVar4 - fVar3;
  local_70 = fVar8;
  FUN_140105030(local_88,&local_78);
  local_98 = 0;
  FUN_14010678c(uVar1,local_88,uVar2);
  return;
}


