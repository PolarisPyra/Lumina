=== FUN_1400189a0 1400189a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400189a0(longlong param_1,int *param_2,longlong param_3)

{
  uint uVar1;
  undefined1 auVar2 [12];
  undefined1 auVar3 [16];
  float fVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong *plVar10;
  undefined8 uVar11;
  undefined8 uVar12;
  double dVar13;
  double dVar14;
  double dVar15;
  float fVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  float fVar20;
  undefined1 auStack_128 [32];
  undefined8 local_108;
  int local_f8;
  int local_f4;
  longlong *local_f0 [2];
  undefined1 local_e0 [8];
  undefined8 uStack_d8;
  undefined1 local_c8 [16];
  undefined8 local_b8;
  ulonglong local_b0;
  
  dVar13 = DAT_140398678;
  local_b0 = DAT_1403f19c0 ^ (ulonglong)auStack_128;
  if ((((**(char **)(*(longlong *)(param_1 + 8) + 0x128) == '\0') ||
       (*(char *)(*(longlong *)(param_1 + 8) + 0x30) != '\0')) && (*(uint *)(param_3 + 0x24) < 0xd))
     && (((0x1760U >> (*(uint *)(param_3 + 0x24) & 0x1f) & 1) != 0 &&
         (*(int *)(param_3 + 0x28) - 3U < 2)))) {
    return;
  }
  dVar15 = (double)(*(int *)(param_3 + 0x4c) - param_2[0xc]) / (double)param_2[0xe];
  dVar15 = (double)FUN_1402a8ee4((double)param_2[3] * (DAT_140398678 - dVar15) +
                                 (double)param_2[1] * dVar15);
  fVar16 = DAT_1403985ec;
  local_f4 = (int)dVar15;
  fVar18 = (float)local_f4;
  fVar19 = fVar18 - DAT_1403986f0;
  fVar20 = fVar18 + DAT_1403986f0;
  dVar15 = (double)((float)(*(int *)(param_3 + 0x38) + *(int *)(param_3 + 0x3c)) * DAT_1403985ec);
  dVar15 = (dVar13 - dVar15) * (double)*param_2 + (double)param_2[2] * dVar15;
  if (*(int *)(param_3 + 0x24) == 4) {
    dVar15 = (double)FUN_1402a8ee4(dVar15);
    fVar18 = DAT_140398620;
    dVar14 = (double)((float)*(int *)(param_3 + 0x38) * fVar16);
    fVar16 = (float)(int)dVar15 - DAT_140398620;
    dVar13 = (double)FUN_1402a8ee4((double)param_2[2] * dVar14 +
                                   (dVar13 - dVar14) * (double)*param_2);
    uVar11 = *(undefined8 *)(param_1 + 0x28);
    uVar12 = *(undefined8 *)(param_1 + 0x160);
    auVar2._4_8_ = uStack_d8;
    auVar2._0_4_ = fVar19;
    local_e0 = (undefined1  [8])(auVar2._0_8_ << 0x20);
    uStack_d8._0_4_ = fVar16;
    uStack_d8._4_4_ = fVar20;
    local_e0._0_4_ = (float)(int)dVar13 + fVar18;
    FUN_140105030(local_f0,local_e0);
    FUN_14010696c(uVar11,local_f0,uVar12);
    uVar11 = *(undefined8 *)(param_1 + 0x28);
    uVar12 = *(undefined8 *)(param_1 + 0xd8);
    FUN_140105030(local_f0,local_e0);
    local_108 = 0;
    FUN_14010678c(uVar11,local_f0,uVar12,fVar18);
    return;
  }
  dVar15 = (double)FUN_1402a8ee4(dVar15);
  fVar4 = DAT_140398620;
  dVar14 = (double)((float)*(int *)(param_3 + 0x38) * fVar16);
  fVar17 = (float)(int)dVar15 - DAT_140398620;
  dVar13 = (double)FUN_1402a8ee4((dVar13 - dVar14) * (double)*param_2 + (double)param_2[2] * dVar14)
  ;
  local_b8 = CONCAT44(DAT_140398690,DAT_140398690);
  local_e0._0_4_ = (float)(int)dVar13 + fVar4;
  local_e0._4_4_ = fVar19;
  uStack_d8._0_4_ = fVar17;
  uStack_d8._4_4_ = fVar20;
  local_c8 = _local_e0;
  dVar13 = (double)FUN_1402a8ee4();
  iVar7 = *(int *)(param_3 + 0x24);
  local_f8 = (int)dVar13;
  if (iVar7 == 1) {
    uVar11 = *(undefined8 *)(param_1 + 0x138);
  }
  else {
    if (iVar7 != 2) {
      if (iVar7 == 3) {
        uVar11 = *(undefined8 *)(param_1 + 0x28);
        uVar12 = *(undefined8 *)(param_1 + 0x150);
        FUN_1401050f4(local_e0,local_c8);
        FUN_1401069c4(uVar11,local_e0,uVar12);
        iVar7 = *(int *)(param_3 + 0x3c);
        uVar11 = *(undefined8 *)(param_1 + 0x28);
        uVar12 = *(undefined8 *)(param_1 + 0x158);
        iVar6 = (param_2[2] - *param_2) * iVar7;
        local_108 = CONCAT44(local_108._4_4_,fVar20);
        if (iVar7 < 1) {
          iVar7 = 0;
        }
        iVar5 = 0x10;
        if (iVar7 < 0x10) {
          iVar5 = iVar7;
        }
        uVar9 = FUN_140105084(local_e0,(float)local_f8 -
                                       (float)(int)((float)iVar6 * fVar16 *
                                                   (float)(&DAT_140348d60)[iVar5]) * DAT_14039860c);
        FUN_14010696c(uVar11,uVar9,uVar12);
        goto LAB_140018ec8;
      }
      if (iVar7 == 5) {
        if ((*(int *)(param_3 + 0x28) - 1U & 0xfffffffb) != 0) goto LAB_140018ec8;
        uVar12 = *(undefined8 *)(param_1 + 0x28);
        for (plVar10 = *(longlong **)(param_3 + 0x58); plVar10 != *(longlong **)(param_3 + 0x60);
            plVar10 = plVar10 + 2) {
          if (*(int *)(*plVar10 + 0x24) == 7) goto LAB_140018d8e;
        }
        uVar11 = *(undefined8 *)(param_1 + 0x180);
      }
      else {
        if (((iVar7 != 6) || ((*(int *)(param_3 + 0x28) - 1U & 0xfffffffa) != 0)) ||
           (*(int *)(param_3 + 0x28) == 6)) goto LAB_140018ec8;
        uVar12 = *(undefined8 *)(param_1 + 0x28);
        for (plVar10 = *(longlong **)(param_3 + 0x58); plVar10 != *(longlong **)(param_3 + 0x60);
            plVar10 = plVar10 + 2) {
          if (*(int *)(*plVar10 + 0x24) == 7) goto LAB_140018d8e;
        }
        uVar11 = *(undefined8 *)(param_1 + 0x168);
      }
      goto LAB_140018ea9;
    }
    uVar11 = *(undefined8 *)(param_1 + 0x140);
  }
  uVar12 = *(undefined8 *)(param_1 + 0x28);
LAB_140018ea9:
  FUN_1401050f4(local_e0,local_c8);
  FUN_1401069c4(uVar12,local_e0,uVar11);
LAB_140018ec8:
  uVar11 = *(undefined8 *)(param_1 + 0x28);
  uVar12 = *(undefined8 *)(param_1 + 0xd8);
  FUN_1401050f4(local_e0,local_c8);
  local_108 = 0;
  FUN_1401067fc(uVar11,local_e0,uVar12,fVar4);
  if (((*(uint *)(param_3 + 0x24) < 0xd) &&
      ((0x1760U >> (*(uint *)(param_3 + 0x24) & 0x1f) & 1) != 0)) && (*(int *)(param_3 + 0x28) == 4)
     ) {
    auVar3._8_8_ = 0;
    auVar3._0_8_ = uStack_d8;
    _local_e0 = auVar3 << 0x40;
    local_f0[0] = (longlong *)0x0;
    lVar8 = FUN_140105a08();
    FUN_140106aec(lVar8,0,0);
    (**(code **)(**(longlong **)(lVar8 + 0x18) + 0x50))(*(longlong **)(lVar8 + 0x18),local_e0);
    if (local_e0 != (undefined1  [8])0x0) {
      (**(code **)(*(longlong *)local_e0 + 0x88))(local_e0,local_f0);
      iVar6 = local_f4;
      iVar7 = local_f8;
      if (local_f0[0] != (longlong *)0x0) {
        fVar19 = (float)local_f8;
        (**(code **)(*local_f0[0] + 0x28))(local_f0[0],CONCAT44((float)(local_f4 + -6),fVar19),0);
        (**(code **)(*local_f0[0] + 0x50))(local_f0[0],CONCAT44(fVar18,(float)(iVar7 + 6)));
        (**(code **)(*local_f0[0] + 0x50))(local_f0[0],CONCAT44((float)(iVar6 + 6),fVar19));
        (**(code **)(*local_f0[0] + 0x50))(local_f0[0],CONCAT44(fVar18,(float)(iVar7 + -6)));
        (**(code **)(*local_f0[0] + 0x40))(local_f0[0],1);
        (**(code **)(*local_f0[0] + 0x48))();
        plVar10 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
        (**(code **)(*plVar10 + 0xb8))
                  (plVar10,local_e0,*(undefined8 *)(*(longlong *)(param_1 + 0x178) + 0x28),0);
        local_108 = 0;
        plVar10 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 8);
        (**(code **)(*plVar10 + 0xb0))
                  (plVar10,local_e0,*(undefined8 *)(*(longlong *)(param_1 + 0xd8) + 0x28),fVar4);
        (**(code **)(*local_f0[0] + 0x10))();
        local_f0[0] = (longlong *)0x0;
      }
      (**(code **)(*(longlong *)local_e0 + 0x10))();
    }
  }
  uVar1 = *(uint *)(param_3 + 0x24);
  if (((0xc < uVar1) || ((0x1760U >> (uVar1 & 0x1f) & 1) == 0)) || (*(int *)(param_3 + 0x28) == 1))
  {
    iVar7 = *(int *)(param_3 + 0x3c);
    iVar6 = (param_2[2] - *param_2) * iVar7;
    if (iVar7 < 1) {
      iVar7 = 0;
    }
    iVar5 = 0x10;
    if (iVar7 < 0x10) {
      iVar5 = iVar7;
    }
    iVar7 = (int)((float)iVar6 * fVar16 * (float)(&DAT_140348d60)[iVar5]);
    if (uVar1 == 3) {
      iVar7 = (int)((double)iVar7 * DAT_140398670);
    }
    uVar11 = *(undefined8 *)(param_1 + 0x28);
    uVar12 = *(undefined8 *)(param_1 + 0x188);
    local_108 = CONCAT44(local_108._4_4_,(float)(local_f4 + 1));
    uVar9 = FUN_140105084(local_e0,(float)local_f8 - (float)iVar7 * DAT_14039860c);
    FUN_14010696c(uVar11,uVar9,uVar12);
  }
  return;
LAB_140018d8e:
  uVar11 = *(undefined8 *)(param_1 + 0x1a8);
  goto LAB_140018ea9;
}


